---
MDArtifact_Type: Snippet
tags: [api, urls]
---
# API URLs
Development and production API base URLs.

<!-- canonical: multi-block snippet, 2 blocks with per-block descriptions and vks fences, 2 tags -->

## Development
Local development server URL.

```javascript
const baseUrl = 'http://localhost:<VK-PORT>';
```

### VKs:

```yaml VKs
VK-PORT: '3000'
```

## Production
Production API base URL.

```javascript
const baseUrl = 'https://api.<VK-DOMAIN>';
```

### VKs:

```yaml VKs
VK-DOMAIN: example.com
```
