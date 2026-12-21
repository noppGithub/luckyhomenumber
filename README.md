# Luckyhomenumber
My friend asked me, "Does the home address number matters?", well I don't know
So I googled, and found several websites saying the similar idea.
I created this app to let my friend check if his home address number is good (lucky).

The app adds up every digit of the address number (anything that isn't a digit counts as 0)
and keeps adding until one digit is left. 1, 2, 4, 5, 6 and 9 are good, 3, 7 and 8 are bad,
and 0 has no explanation.

It has two parts:

- `backend/`: a Rust API built with [Axum](https://github.com/tokio-rs/axum).
- `frontend/`: a [Next.js](https://nextjs.org) site that calls the API.

## Run it locally

You need Rust (stable) and Node.js 20 or newer.

```sh
# 1. Start the API on http://localhost:8080
cd backend
cargo run

# 2. In another terminal, start the site on http://localhost:3000
cd frontend
npm install
npm run dev
```

## API

`GET /api/check?address=1488/186`

```json
{
  "address": "1488/186",
  "number": 9,
  "verdict": "good",
  "reason": "ดีมากทำการอันใดจักมีคนมาคอยเสนอตัวรับใช้ใกล้ชิดปรับทุกข์ผูกมิตรเสมอ เป็นมงคลนักแล",
  "message": "Your address number 1488/186 is good because ดีมาก..."
}
```

`verdict` is `good`, `bad` or `out_of_scope`. A missing or empty address returns 400 with
`{"error": "You have to specify your home address e.g. 1314/123"}`.
Addresses longer than 200 characters also return 400.

`GET /health` returns `ok`.

## Settings

| Where | Variable | Default | What it does |
| --- | --- | --- | --- |
| backend | `PORT` | `8080` | Port the API listens on |
| frontend | `BACKEND_URL` | `http://localhost:8080` | Where the site sends checks, read by the server on each request |

The browser only talks to the Next.js site, which forwards `/api/check` to the Rust API,
so the API needs no CORS setup.

## Tests

```sh
cd backend && cargo test
cd frontend && npm run build
```

## The old Python library

Versions up to 0.0.3 were a Python package on PyPI (`pip install luckyhomenumber`).
That code is still in this repository's history, and the PyPI release is unchanged.
