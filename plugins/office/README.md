# office — officecli 官方 SKILL 收录插件

officecli(AI 友好 Office CLI,单二进制零依赖):.docx/.xlsx/.pptx 的创建、检查、排版审计与修改。本插件收录上游官方 SKILL.md 逐字(iOfficeAI/OfficeCLI),CLI 本体在宿主机 PATH。

## skill

| skill | 来源 | 用途 |
|-------|------|------|
| officecli | 官方原文(iOfficeAI/OfficeCLI) | 三层策略(读→DOM 编辑→原 XML)、help 系统优先(不确定就 help 不猜)、驻留模式(60s 空闲) |

## 上游

- CLI:[iOfficeAI/OfficeCLI](https://github.com/iOfficeAI/OfficeCLI)(`officecli --version` 验证;装道:官网 install.ps1 / install.sh,或 release 直下 win-x64.exe)
- 本机装位(D:\agent-runtime 统一):`D:\agent-runtime\bin\officecli.exe`

官方原文逐字收录:运行时手册以 `officecli help` 为准。
