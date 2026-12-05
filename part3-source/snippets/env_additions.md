# Generate a development-only key (never commit a real one):

```bash
python3 - <<'PY'
import base64, secrets
print(base64.b64encode(secrets.token_bytes(32)).decode())
PY
```

Then add to your local .env (placeholder only in .env.example):

```
CONTENT_ENCRYPTION_KEY_V1=<generated-base64-value>
```
