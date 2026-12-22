---
MDArtifact_Type: LeetCode
LeetCode_Type: package
LeetCode_Difficulty: easy
LeetCode_Status: unsolved
tags: [leetcode]
---
# Case
```yaml leetcode
test:
  checks:
    - name: a
      kind: build
      argv: ["make"]
    - name: b
      kind: build
      argv: ["make", "b"]
```

## Tests
```json
[{"input": {}, "expected": 1}]
```

```json check=zzz
[{"input": {}, "expected": 2}]
```

```json check=b
[{"input": {}, "expected": 3}]
```
