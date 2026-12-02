---
MDArtifact_Type: Template
title: rs-render-choice-default
language: js
---

```js
env=<VK-env>
```

vars:
```yaml VKs
VK-env:
  - dev
  - prod
VK-users:
  - id: 1
    name: Alice Smith
    tags:
      - core
      - ops
  - id: 2
    name: Bob Jones
    tags: []
VK-db:
  host: localhost
  port: "5432"
VK-none: []
```
