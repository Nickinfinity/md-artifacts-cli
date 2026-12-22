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
  - name: a
    dir: a
    install: ["x"]
    start: ["y"]
    dependsOn: [b]
  - name: b
    dir: b
    install: ["x"]
    start: ["y"]
    dependsOn: [a]
```
