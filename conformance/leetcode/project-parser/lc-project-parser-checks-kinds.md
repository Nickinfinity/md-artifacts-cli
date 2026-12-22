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
    - name: r
      kind: render
    - name: cl
      kind: class
    - name: u
      kind: teleport
    - name: h
      kind: http
    - name: b
      kind: build
      argv: "npm run build"
    - name: d
      kind: dom-assert
    - name: c
      kind: call
      file: a.ts
    - name: ok
      kind: build
      argv: ["npm", "run", "build"]
      dir: web
```
