# @ever-co/app-token

Verify an app identity issued by a gateway. The host supplies the compact token, trusted public keys, expected scope and current time. This package runs in a worker or Node with Web Crypto.

```ts
import { verifyAppIdentity, type AppScope } from '@ever-co/app-token'

async function canRead(request: Request, keys: unknown, scope: AppScope) {
  const token = request.headers.get('X-Ever-Identity')
  if (!token) return false
  const result = await verifyAppIdentity(token, keys, scope, Math.floor(Date.now() / 1000))
  return result.ok && result.identity.roles.includes('reader')
}
```

Set `scope.issuer` to the gateway origin, `scope.appId` to the deployment’s app ID and `scope.environment` to its exact environment. A preview uses `preview:<name>`. Read public keys from the trusted gateway’s `/.well-known/ever-apps/jwks.json` endpoint. Keep them for at most ten minutes. On `unknown_key`, refresh once and repeat verification with the current time. Reject every other failure. Never take the keys or expected scope from a request.

Use the signed subject and workspace to identify a principal. People in a local preview can have no session. Visitors have kind `nobody` and no roles. Do not log the token or put it in a response.

See the [verification rules and test cases](https://github.com/ever-co/primitives/tree/develop/spec/app-token).
