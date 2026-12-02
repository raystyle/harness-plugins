---
name: ports
description: Manage tailcat serve panel port mappings and service forwards. Lists mappings, starts one by port table or service-side spec, stops one, or starts a local listener forwarding to a remote port. Use when the user says 端口映射、端口转发、起端口、开面板端口、服务映射、port forward、port mapping、expose port. Do not use for live byte pipes (use pipes) or recorded messages (use streams send).
---

# ports — 端口映射域(agent-primitives 五入口)

tailcat serve 面板端口与服务映射。

## 命令

```bash
ports ls [host]                          # 映射面清单
ports start <spec>                       # 起映射(见 spec 形)
ports close <地址或pid>                   # 停映射
ports fwd <addr> <local>:<remote-port>   # 本地起听转发(0 = 空口)
ports send <id> <spec>                   # 留痕知会(入流 + hc send 一发)
```

spec 形:纯端口 `8080` = serve 面板端口;`端口:IP:端口` = 服务侧映射(被服务端口);`all` = 全量;`exit-node` = 出口节点。

## 示例

```bash
ports ls
ports start 8123
ports close tcADDR
ports fwd tcADDR 15555:5555
```

## 边界

- carry 域已退役;ports 直入五入口
- 旗标全集以 `ports --llms` 为准(真源在 agent-primitives 仓)
