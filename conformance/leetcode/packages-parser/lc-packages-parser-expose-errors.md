---
MDArtifact_Type: LeetCode
LeetCode_Type: stack
LeetCode_Difficulty: easy
LeetCode_Status: unsolved
tags: [leetcode]
---
# Case
```yaml leetcode
packages:
  - name: api
    dir: a
    install: ["a"]
    start: ["b"]
    exposeAs:
      lower: "http://127.0.0.1:${PORT}"
      LD_PRELOAD: "http://127.0.0.1:${PORT}"
      API_PORT: "${PORT}"
      OK_URL: "http://127.0.0.1:${PORT}"
```
