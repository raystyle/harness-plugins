# /// script
# requires-python = ">=3.10"
# dependencies = [
#   "claude-agent-sdk",
#   "pyyaml",
# ]
# ///
"""Skill 意图触发评估：用 Claude Agent SDK 开会话，从消息流里抓 Skill 工具调用。

用法（需要 ANTHROPIC_API_KEY，或 Bedrock / Vertex / Foundry 的等价环境变量）::

    uv run /tmp/skill_trigger_eval.py --skill ./SKILL.md --cases ./cases.json
    uv run /tmp/skill_trigger_eval.py --skill ./SKILL.md --cases ./cases.json --dry-run
    uv run /tmp/skill_trigger_eval.py --self-check

cases.json::

    {
      "cases": [
        {"id": "should", "prompt": "把这段改动总结一下并标出风险", "expect_trigger": true},
        {"id": "should-not", "prompt": "1+1 等于几？只回答数字。", "expect_trigger": false}
      ]
    }

每例单独一次 query()，会话之间不共享上下文。判定只看主会话里有没有
对目标 skill 的 Skill 工具调用，不评判回答质量。

本文件在编写时未在本机执行：环境没有 python3 / uv，也没有 ANTHROPIC_API_KEY。
"""

from __future__ import annotations

import argparse
import asyncio
import json
import shutil
import sys
import tempfile
from pathlib import Path
from typing import Any

import yaml


def split_frontmatter(text: str) -> tuple[dict[str, Any], str]:
    """Split a SKILL.md into a YAML mapping and the markdown body."""
    if text.startswith("\ufeff"):
        text = text[1:]
    lines = text.splitlines(keepends=True)
    if not lines or lines[0].strip() != "---":
        return {}, text
    end = None
    for index in range(1, len(lines)):
        if lines[index].strip() == "---":
            end = index
            break
    if end is None:
        raise ValueError("SKILL.md frontmatter has no closing ---")
    raw = "".join(lines[1:end])
    body = "".join(lines[end + 1 :])
    loaded = yaml.safe_load(raw) if raw.strip() else {}
    if loaded is None:
        loaded = {}
    if not isinstance(loaded, dict):
        raise ValueError("SKILL.md frontmatter is not a mapping")
    return loaded, body


def as_bool(value: Any) -> bool:
    if isinstance(value, bool):
        return value
    if value is None:
        return False
    if isinstance(value, str):
        return value.strip().lower() in {"1", "true", "yes", "on"}
    return bool(value)


def skill_identity(frontmatter: dict[str, Any], skill_path: Path) -> str:
    """Name the Skill tool will be asked to invoke.

    Claude Code uses frontmatter ``name`` when set, otherwise the directory
    that contains SKILL.md. See the frontmatter reference.
    """
    raw = frontmatter.get("name")
    if isinstance(raw, str) and raw.strip():
        name = raw.strip()
    elif skill_path.name == "SKILL.md":
        name = skill_path.parent.name
    else:
        raise ValueError(
            "SKILL.md has no frontmatter name and is not named SKILL.md "
            "inside a skill directory"
        )
    if not name or name in {".", ".."} or "/" in name or "\\" in name:
        raise ValueError(f"unusable skill name: {name!r}")
    return name


def invoked_skill_matches(invoked: str, target: str) -> bool:
    """Match the official plugin-eval input_match shape.

    The documented pattern is ``"skill": "<name>"`` or
    ``"skill": "<plugin>:<name>"``. A leading slash is stripped because the
    Skill tool accepts it for compatibility.
    """
    text = invoked.strip()
    if text.startswith("/"):
        text = text[1:]
    if text == target:
        return True
    prefix, separator, rest = text.rpartition(":")
    return bool(separator and prefix) and rest == target


def load_cases(path: Path) -> list[dict[str, Any]]:
    payload = json.loads(path.read_text(encoding="utf-8"))
    if isinstance(payload, list):
        cases = payload
    elif isinstance(payload, dict) and isinstance(payload.get("cases"), list):
        cases = payload["cases"]
    else:
        raise ValueError("cases file must be a list or an object with a cases list")
    normalized: list[dict[str, Any]] = []
    for index, case in enumerate(cases, start=1):
        if not isinstance(case, dict):
            raise ValueError(f"case {index} is not an object")
        prompt = case.get("prompt")
        if not isinstance(prompt, str) or not prompt.strip():
            raise ValueError(f"case {index} needs a non-empty prompt string")
        expect = case.get("expect_trigger")
        if not isinstance(expect, bool):
            raise ValueError(f"case {index} expect_trigger must be JSON true or false")
        case_id = case.get("id")
        if not isinstance(case_id, str) or not case_id.strip():
            case_id = f"case-{index}"
        normalized.append(
            {
                "id": case_id,
                "prompt": prompt,
                "expect_trigger": expect,
            }
        )
    if not normalized:
        raise ValueError("cases file has no cases")
    return normalized


def prepare_sandbox(skill_path: Path, skill_name: str) -> Path:
    """Project dir whose only project skill is the one under test.

    ``setting_sources=["project"]`` still walks parents up to the git root.
    A temp directory under /tmp is outside a repo on a normal machine. The
    ``skills=[name]`` filter hides any other discovered skill from the model.
    """
    root = Path(tempfile.mkdtemp(prefix="skill-trigger-eval-"))
    destination = root / ".claude" / "skills" / skill_name
    destination.mkdir(parents=True)
    shutil.copyfile(skill_path, destination / "SKILL.md")
    return root


def build_options(
    *,
    sandbox: Path,
    skill_name: str,
    max_turns: int,
    max_budget_usd: float,
    model: str | None,
    effort: str | None,
    read_tools: bool,
    system_prompt_mode: str,
) -> Any:
    from claude_agent_sdk import ClaudeAgentOptions

    tools = ["Skill"]
    if read_tools:
        # Closer to plugin eval's pre-approved read-only set. Skill-only
        # sessions change the tool-choice distribution.
        tools = ["Skill", "Read", "Glob", "Grep"]

    system_prompt: Any = None
    if system_prompt_mode == "claude_code":
        # Explicit Claude Code preset. "default" leaves this None, which the
        # SDK also resolves through the bundled CLI's own prompt builder.
        system_prompt = {"type": "preset", "preset": "claude_code"}

    kwargs: dict[str, Any] = {
        "cwd": str(sandbox),
        "setting_sources": ["project"],
        "skills": [skill_name],
        "tools": tools,
        "permission_mode": "dontAsk",
        "strict_mcp_config": True,
        "max_turns": max_turns,
        "max_budget_usd": max_budget_usd,
        "system_prompt": system_prompt,
    }
    if model:
        kwargs["model"] = model
    if effort:
        kwargs["effort"] = effort
    return ClaudeAgentOptions(**kwargs)


def _block_name(block: Any) -> str | None:
    name = getattr(block, "name", None)
    return name if isinstance(name, str) else None


def _init_view(message: Any) -> dict[str, Any] | None:
    if getattr(message, "subtype", None) != "init":
        return None
    data = getattr(message, "data", None)
    if not isinstance(data, dict):
        data = {}
    skills = data.get("skills", getattr(message, "skills", None))
    tools = data.get("tools", getattr(message, "tools", None))
    return {
        "model": data.get("model", getattr(message, "model", None)),
        "tools": tools,
        "skills": skills,
        "slash_commands": data.get(
            "slash_commands", getattr(message, "slash_commands", None)
        ),
    }


async def run_case(prompt: str, options: Any, target: str) -> dict[str, Any]:
    from claude_agent_sdk import AssistantMessage, ResultMessage, ToolUseBlock, query

    skill_calls: list[dict[str, Any]] = []
    other_tools: list[dict[str, Any]] = []
    init: dict[str, Any] | None = None
    result: dict[str, Any] = {}
    assistant_turn = 0
    error: str | None = None

    try:
        async for message in query(prompt=prompt, options=options):
            viewed = _init_view(message)
            if viewed is not None and init is None:
                init = viewed

            parent = getattr(message, "parent_tool_use_id", None)
            if isinstance(message, AssistantMessage) and parent is None:
                assistant_turn += 1

            content = getattr(message, "content", None)
            if isinstance(message, AssistantMessage) and isinstance(content, list):
                turn = assistant_turn if parent is None else None
                for block in content:
                    if not isinstance(block, ToolUseBlock):
                        continue
                    record = {
                        "turn": turn,
                        "parent_tool_use_id": parent,
                        "tool": block.name,
                        "input": block.input,
                    }
                    if block.name == "Skill":
                        invoked = ""
                        tool_input = block.input if isinstance(block.input, dict) else {}
                        raw_skill = tool_input.get("skill")
                        if isinstance(raw_skill, str):
                            invoked = raw_skill
                        record["skill"] = invoked
                        record["matched"] = invoked_skill_matches(invoked, target)
                        if "args" in tool_input:
                            record["args"] = tool_input.get("args")
                        skill_calls.append(record)
                    else:
                        other_tools.append(record)

            if isinstance(message, ResultMessage):
                result = {
                    "subtype": message.subtype,
                    "is_error": getattr(message, "is_error", None),
                    "num_turns": getattr(message, "num_turns", None),
                    "total_cost_usd": getattr(message, "total_cost_usd", None),
                    "session_id": getattr(message, "session_id", None),
                }
    except Exception as exc:
        # A single-shot query() raises after it yields an error result
        # (max_turns, max_budget_usd). The tool calls above are still valid.
        error = f"{type(exc).__name__}: {exc}"

    matched = [call for call in skill_calls if call.get("matched")]
    off_target = [call for call in skill_calls if not call.get("matched")]
    first_turn = next((call["turn"] for call in matched if call["turn"]), None)
    return {
        "triggered": bool(matched),
        "first_trigger_turn": first_turn,
        "skill_calls": skill_calls,
        "off_target_skills": off_target,
        "other_tools": other_tools,
        "init": init,
        "result": result,
        "error": error,
        "assistant_turns_seen": assistant_turn,
    }


def verdict_for(expect_trigger: bool, observed: dict[str, Any]) -> str:
    subtype = (observed.get("result") or {}).get("subtype")
    saw_model = observed["assistant_turns_seen"] > 0 or subtype is not None
    if observed["error"] and not saw_model:
        return "error"
    if observed["triggered"] == expect_trigger:
        return "pass"
    return "fail"


def summarize(cases: list[dict[str, Any]]) -> dict[str, int]:
    summary = {
        "n": len(cases),
        "passed": 0,
        "failed": 0,
        "errors": 0,
        "false_positives": 0,
        "false_negatives": 0,
        "off_target": 0,
    }
    for case in cases:
        verdict = case["verdict"]
        if verdict == "pass":
            summary["passed"] += 1
        elif verdict == "fail":
            summary["failed"] += 1
            if case["expect_trigger"] and not case["triggered"]:
                summary["false_negatives"] += 1
            elif not case["expect_trigger"] and case["triggered"]:
                summary["false_positives"] += 1
        else:
            summary["errors"] += 1
        if case.get("off_target_skills"):
            summary["off_target"] += 1
    return summary


def print_human(report: dict[str, Any]) -> None:
    skill = report["skill"]
    print(
        f"skill {skill['name']}  disable_model_invocation={skill['disable_model_invocation']}",
        file=sys.stderr,
    )
    if skill.get("description"):
        description = skill["description"].replace("\n", " ")
        print(f"description: {description[:240]}", file=sys.stderr)
    for case in report["cases"]:
        mark = {"pass": "PASS", "fail": "FAIL", "error": "ERR"}.get(
            case["verdict"], case["verdict"]
        )
        print(
            f"[{mark}] {case['id']}  expect={case['expect_trigger']}  "
            f"triggered={case['triggered']}  turn={case['first_trigger_turn']}  "
            f"cost={case['result'].get('total_cost_usd')}",
            file=sys.stderr,
        )
        if case["error"]:
            print(f"       {case['error']}", file=sys.stderr)
    summary = report["summary"]
    print(
        f"{summary['passed']}/{summary['n']} passed  "
        f"false_positives={summary['false_positives']}  "
        f"false_negatives={summary['false_negatives']}  "
        f"errors={summary['errors']}",
        file=sys.stderr,
    )


def self_check() -> int:
    import inspect
    from importlib.metadata import version

    import claude_agent_sdk
    from claude_agent_sdk import (
        AssistantMessage,
        ClaudeAgentOptions,
        ResultMessage,
        ToolUseBlock,
        query,
    )

    fields = set(ClaudeAgentOptions.__dataclass_fields__)
    required = {
        "skills",
        "tools",
        "allowed_tools",
        "setting_sources",
        "permission_mode",
        "max_turns",
        "max_budget_usd",
        "strict_mcp_config",
        "system_prompt",
        "effort",
    }
    missing = sorted(required - fields)
    block_fields = set(ToolUseBlock.__dataclass_fields__)
    payload = {
        "package_version": version("claude-agent-sdk"),
        "module_file": getattr(claude_agent_sdk, "__file__", None),
        "query_is_async_iter": inspect.isasyncgenfunction(query)
        or asyncio.iscoroutinefunction(query),
        "missing_option_fields": missing,
        "tool_use_block_fields": sorted(block_fields),
        "assistant_has_content": "content" in AssistantMessage.__dataclass_fields__,
        "result_has_subtype": "subtype" in ResultMessage.__dataclass_fields__,
    }
    json.dump(payload, sys.stdout, indent=2)
    sys.stdout.write("\n")
    if missing or not payload["query_is_async_iter"]:
        return 2
    if not {"id", "name", "input"} <= block_fields:
        return 2
    return 0


def parse_args(argv: list[str]) -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--skill", type=Path, help="Path to SKILL.md")
    parser.add_argument("--cases", type=Path, help="JSON file of prompts")
    parser.add_argument(
        "--dry-run",
        action="store_true",
        help="Parse the skill and cases, print the session plan, do not call the model",
    )
    parser.add_argument(
        "--self-check",
        action="store_true",
        help="Import the SDK and print the fields this script relies on",
    )
    parser.add_argument("--max-turns", type=int, default=2)
    parser.add_argument("--max-budget-usd", type=float, default=0.10)
    parser.add_argument(
        "--model",
        default="haiku",
        help="CLI model alias or full id. Default haiku to keep a trigger screen cheap; "
        "confirm on the model you ship, because triggering is model-dependent",
    )
    parser.add_argument(
        "--effort",
        default=None,
        choices=["low", "medium", "high", "xhigh", "max"],
        help="Leave unset to keep the CLI default. low is cheaper and can change triggering",
    )
    parser.add_argument(
        "--read-tools",
        action="store_true",
        help="Also expose Read, Glob, and Grep. Default is Skill only",
    )
    parser.add_argument(
        "--system-prompt",
        default="claude_code",
        choices=["claude_code", "default"],
        help="claude_code sends the claude_code preset. default omits system_prompt "
        "and lets the bundled CLI build its usual prompt. Neither is an empty prompt; "
        "a custom string would replace the prompt that carries the skill listing, so this script does not offer one",
    )
    parser.add_argument("--out", type=Path, default=None, help="Also write the JSON report here")
    parser.add_argument(
        "--keep-sandbox",
        action="store_true",
        help="Leave the temp project directory in place",
    )
    return parser.parse_args(argv)


def skill_report(path: Path) -> dict[str, Any]:
    text = path.read_text(encoding="utf-8")
    frontmatter, body = split_frontmatter(text)
    name = skill_identity(frontmatter, path)
    description = frontmatter.get("description")
    when_to_use = frontmatter.get("when_to_use")
    if not isinstance(description, str):
        description = ""
    if not isinstance(when_to_use, str):
        when_to_use = ""
    return {
        "name": name,
        "description": description,
        "when_to_use": when_to_use,
        "disable_model_invocation": as_bool(frontmatter.get("disable-model-invocation")),
        "source": str(path),
        "body_chars": len(body),
        "frontmatter_keys": sorted(str(key) for key in frontmatter),
    }


async def evaluate(args: argparse.Namespace, skill: dict[str, Any], cases: list[dict[str, Any]]) -> dict[str, Any]:
    sandbox = prepare_sandbox(Path(skill["source"]), skill["name"])
    rows: list[dict[str, Any]] = []
    try:
        options = build_options(
            sandbox=sandbox,
            skill_name=skill["name"],
            max_turns=args.max_turns,
            max_budget_usd=args.max_budget_usd,
            model=args.model,
            effort=args.effort,
            read_tools=args.read_tools,
            system_prompt_mode=args.system_prompt,
        )
        for case in cases:
            if case["prompt"].lstrip().startswith("/"):
                # A leading slash is user dispatch, not a description match.
                # Sending it would make expect_trigger true pass for the wrong reason.
                print(
                    f"error: {case['id']} starts with '/'; rewrite it as a natural "
                    "request. Slash dispatch invokes the skill even when the "
                    "description would not.",
                    file=sys.stderr,
                )
                rows.append(
                    {
                        "id": case["id"],
                        "prompt": case["prompt"],
                        "expect_trigger": case["expect_trigger"],
                        "verdict": "error",
                        "triggered": False,
                        "first_trigger_turn": None,
                        "skill_calls": [],
                        "off_target_skills": [],
                        "other_tools": [],
                        "init": None,
                        "result": {},
                        "error": "prompt starts with '/'; not an intent-trigger sample",
                        "assistant_turns_seen": 0,
                    }
                )
                continue
            observed = await run_case(case["prompt"], options, skill["name"])
            row = {
                "id": case["id"],
                "prompt": case["prompt"],
                "expect_trigger": case["expect_trigger"],
                "verdict": verdict_for(case["expect_trigger"], observed),
                **observed,
            }
            rows.append(row)
    finally:
        if args.keep_sandbox:
            print(f"sandbox: {sandbox}", file=sys.stderr)
        else:
            shutil.rmtree(sandbox, ignore_errors=True)

    tools = ["Skill", "Read", "Glob", "Grep"] if args.read_tools else ["Skill"]
    return {
        "skill": skill,
        "session": {
            "tools": tools,
            "skills": [skill["name"]],
            "setting_sources": ["project"],
            "permission_mode": "dontAsk",
            "max_turns": args.max_turns,
            "max_budget_usd": args.max_budget_usd,
            "system_prompt": args.system_prompt,
            "model": args.model,
            "effort": args.effort,
            "strict_mcp_config": True,
        },
        "cases": rows,
        "summary": summarize(rows),
    }


def main(argv: list[str]) -> int:
    args = parse_args(argv)
    if args.self_check:
        return self_check()
    if args.skill is None or args.cases is None:
        print("error: --skill and --cases are required", file=sys.stderr)
        return 2
    if not args.skill.is_file():
        print(f"error: skill file not found: {args.skill}", file=sys.stderr)
        return 2
    if not args.cases.is_file():
        print(f"error: cases file not found: {args.cases}", file=sys.stderr)
        return 2

    try:
        skill = skill_report(args.skill)
        cases = load_cases(args.cases)
    except (OSError, ValueError, yaml.YAMLError) as exc:
        print(f"error: {exc}", file=sys.stderr)
        return 2

    if not skill["description"] and not skill["when_to_use"]:
        print(
            "warning: no description or when_to_use; Claude Code falls back to "
            "the first non-empty body line, and disable-model-invocation skills "
            "are omitted from the listing entirely",
            file=sys.stderr,
        )
    if skill["disable_model_invocation"]:
        print(
            "warning: disable-model-invocation is true, so the description is not "
            "in the listing and the model is not supposed to call this skill. "
            "expect_trigger true cases should fail",
            file=sys.stderr,
        )
    if "paths" in skill["frontmatter_keys"]:
        print(
            "warning: this skill sets paths. Claude Code can refuse to auto-invoke "
            "when those globs do not match, and the sandbox has no project files",
            file=sys.stderr,
        )

    if args.dry_run:
        report = {
            "dry_run": True,
            "skill": skill,
            "cases": cases,
            "session": {
                "tools": ["Skill", "Read", "Glob", "Grep"] if args.read_tools else ["Skill"],
                "skills": [skill["name"]],
                "setting_sources": ["project"],
                "permission_mode": "dontAsk",
                "system_prompt": args.system_prompt,
                "model": args.model,
                "effort": args.effort,
                "max_turns": args.max_turns,
                "max_budget_usd": args.max_budget_usd,
            },
        }
        json.dump(report, sys.stdout, ensure_ascii=False, indent=2)
        sys.stdout.write("\n")
        return 0

    report = asyncio.run(evaluate(args, skill, cases))
    text = json.dumps(report, ensure_ascii=False, indent=2)
    sys.stdout.write(text + "\n")
    if args.out:
        args.out.write_text(text + "\n", encoding="utf-8")
    print_human(report)
    if report["summary"]["errors"]:
        return 2
    if report["summary"]["failed"]:
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
