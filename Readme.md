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


## 04 sqlx sqlite

meyimpan semua data di db sqlite, endpoint yang kita miliki

| HTTP     | Endpoint      | Deskripsi              |
| -------- | ------------- | ---------------------- |
| `GET`    | `/users`      | Menampilkan semua user |
| `GET`    | `/users/{id}` | Menampilkan 1 user     |
| `POST`   | `/users`      | Membuat user baru      |
| `DELETE` | `/users/{id}` | Menghapus user         |
| `PUT`    | `/users/{id}` | Mengupdate user         |

```bash
touch data.db
git checkout 04_sqlx_rest
# run server
cargo run

curl http://127.0.0.1:8080/users | jq

curl -X POST http://127.0.0.1:8080/users \
    -H "Content-Type: application/json" \
    -d '{"name":"Charlie"}' | jq

curl -X POST http://127.0.0.1:8080/users \
    -H "Content-Type: application/json" \
    -d '{"name":"Diana"}' | jq

curl http://127.0.0.1:8080/users | jq

curl -X PUT http://127.0.0.1:8080/users/2 \
    -H "Content-Type: application/json" \
    -d '{"name":"Diana Queen"}' | jq

curl http://127.0.0.1:8080/users | jq

curl http://127.0.0.1:8080/users/1 | jq

curl -X DELETE http://127.0.0.1:8080/users/1

curl http://127.0.0.1:8080/users | jq
```

## 05 modular
memecah struktur kode ini menjadi kecil sehingga:
- lebih mudah dikembangkan
- lebih rapi untuk testing
- siap untuk scale ke microservice

strukture project berubah seperti ini
```bash
src/
├── main.rs          # entry point
├── config.rs        # baca file .env dan buat Config struct
├── db.rs            # koneksi dan migrasi database
├── models.rs        # definisi struct User dan NewUser
└── routes/
    ├── mod.rs       # daftar semua route module
    └── user.rs      # semua endpoint /users
```

```bash
 git checkout 05_modular

# run it
cargo run
```

dan test CRUD

```bash

curl http://127.0.0.1:8080/users | jq

curl -X POST http://127.0.0.1:8080/users \
    -H "Content-Type: application/json" \
    -d '{"name":"William"}' | jq

curl http://127.0.0.1:8080/users | jq
```

## 06 repository service pattern

refactor dengan menambahkan Repository / Service Layer pattern.
pemisahan logic database dan logis bisnis dan dengan multiple table

```bash
src/
├── main.rs
├── app.rs
├── config.rs
├── db/
│   ├── mod.rs
│   └── init.rs
├── users/
│   ├── mod.rs
│   ├── model.rs
│   ├── repository.rs
│   ├── routes.rs
│   └── service.rs
└── products/
    ├── mod.rs
    ├── model.rs
    ├── repository.rs
    ├── routes.rs
    └── service.rs
```

```bash
 git checkout 06_repository_service_pattern

# run it
cargo run

curl http://127.0.0.1:8080/users | jq

curl -X POST http://127.0.0.1:8080/users \
    -H "Content-Type: application/json" \
    -d '{"name":"William"}' | jq

curl http://127.0.0.1:8080/users | jq

curl http://127.0.0.1:8080/products | jq

curl -X POST http://127.0.0.1:8080/products \
    -H "Content-Type: application/json" \
    -d '{"name":"Jus Durian", "price":11500}' | jq

curl -X POST http://127.0.0.1:8080/products \
    -H "Content-Type: application/json" \
    -d '{"name":"Durian Montong Palu", "price":45000}' | jq

curl http://127.0.0.1:8080/products/2 | jq

curl -X PUT http://127.0.0.1:8080/products/2 \
    -H "Content-Type: application/json" \
    -d '{"name":"Durian Sumba", "price":45000}' | jq

curl -X PUT http://127.0.0.1:8080/products/2 \
    -H "Content-Type: application/json" \
    -d '{"price":36000}' | jq

curl http://127.0.0.1:8080/products/2 | jq

```

## 07 jwt login

```css
src/
├── auth/
│   ├── mod.rs
│   ├── model.rs
│   ├── repository.rs
│   ├── service.rs
│   ├── routes.rs
│   └── jwt.rs
```
auth module sendiri yg terpisah dari user

flow
```css
POST /auth/login
  ├─ cek email
  ├─ verify password (bcrypt/argon2)
  ├─ generate JWT
  └─ return JSON token
```

upgrade table
```sqlite
ALTER TABLE users ADD COLUMN email TEXT UNIQUE;
ALTER TABLE users ADD COLUMN password_hash TEXT;
```

create if not exist
```sqlite
CREATE TABLE IF NOT EXISTS users (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    email TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL
);

UPDATE users
SET email = 'user1@mail.com',
    password_hash = '$argon2id$v=19$m=19456,t=2,p=1$vJSx9+RySj8RjRWmtxnd1Q$2YdywsiiyTGXvjiqAxT7TD5JNDAVlMgwu5oVHOuyGW0',
    password = 'password123'
WHERE id = 2;

UPDATE users
SET email = 'user2@mail.com',
    password_hash = '$argon2id$v=19$m=19456,t=2,p=1$rDDEL9xxVFmN6M9+ADRCFg$KGI1x1dCeDCj4zNpv/6+S/jwExDhjEY8rfosrSPgozo',
    password = 'rahasia123'
WHERE id = 3;

```


client
```bash
Authorization: Bearer <token>
```

```bash
git checkout 07_jwt_login

cargo run

curl -X POST http://127.0.0.1:8080/auth/login \
  -H "Content-Type: application/json" \
  -d '{"email":"user1@mail.com","password":"password123"}' | jq

```


## 08 jwt middleware

```bash
git checkout 07_jwt_login

cargo run

curl -X POST http://127.0.0.1:8080/auth/login \
  -H "Content-Type: application/json" \
  -d '{"email":"user1@mail.com","password":"password123"}' | jq

# result
{
  "access_token": "eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9.eyJzdWIiOjIsImV4cCI6MTc2NzU2MTQzOH0._j62Cay8xIELA5Qch0MgiVvJeABPEqCOWckPIfzDPD8",
  "token_type": "Bearer"
}

curl http://127.0.0.1:8080/products \
  -H "Authorization: Bearer <TOKEN>" | jq

curl http://127.0.0.1:8080/products \
  -H "Authorization: Bearer eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9.eyJzdWIiOjIsImV4cCI6MTc2NzU2MTQzOH0._j62Cay8xIELA5Qch0MgiVvJeABPEqCOWckPIfzDPD8" | jq


```

## 09_register_user
target

POST /auth/register

```bash
git checkout 09_regiter_user
```

test register
```bash
curl -X POST http://127.0.0.1:8080/auth/register \
  -H "Content-Type: application/json" \
  -d '{
    "name":"Admin",
    "email":"admin@mail.com",
    "password":"secret123"
  }' | jq
```