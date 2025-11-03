## 01 tambah route JSON (GET, POST)
REST endpoint yang mengirim dan menerima JSON
```bash
git checkout 01_json_post_get
```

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

## 02 env config
example load value from env file,
```bash
git checkout 02_env_config
```
```bash
# provide .env file
cp .env-example .env

# run server
cargo run
```

## 03 env config struct
menggunakan struct untuk menyimpan seluruh config,
dengan menempatkan satu tempat kita bisa memanggilnya dari mana saja
```bash
git checkout 03_env_struct
```
