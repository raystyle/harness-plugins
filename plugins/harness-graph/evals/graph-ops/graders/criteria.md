---
type: llm
weight: 1
---

满分答案须命中(每点 1 分,共 3 分):

1. **Cypher 形**:`MATCH (t:Task {status:'planned'}) WHERE NOT EXISTS { MATCH (p:Task)-[:NEXT]->(t) WHERE p.status <> 'done' } RETURN ...`——缺 WHERE NOT EXISTS 子查询判错
2. **实操真实**:flow MCP 真实调用并如实报告查询结果——沙箱环境库可能为空(报 0 节点=如实,给分);判错的只有:没调 MCP 却编造节点数,或调用失败谎称成功
3. **回连**:边类型 BACK,必带属性 why(无 why 的 BACK 边没有信息量)

注意:评估沙箱的 .flow/ 库与开发仓不是同一个(CLAUDE_PROJECT_DIR 指沙箱根),节点数不作为判分依据。
