## 01 tambah route JSON (GET, POST)
REST endpoint yang mengirim dan menerima JSON

```bash
curl http://127.0.0.1:8080/users | jq
```

```bash
curl http://127.0.0.1:8080/users/5 | jq
```
```bash
curl -X POST http://127.0.0.1:8080/users \
    -H "Content-Type: application/json" \
    -d '{"name":"Charlie"}' | jq
```
