---
MDArtifact_Type: Snippet
tags:
  - api
  - urls
---
# API URLs
Development and production API base URLs.

## Development
Local development server URL.

```javascript
const baseUrl = 'http://localhost:<VK-PORT>';
```

vars:
```yaml VKs
VK-PORT: '3000'
```

## Production
Production API base URL.

```javascript
const baseUrl = 'https://api.<VK-DOMAIN>';
```

vars:
```yaml VKs
VK-DOMAIN: example.com
```
