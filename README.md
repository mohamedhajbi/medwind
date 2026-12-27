# MedWind

[![CI](https://github.com/mohamedhajbi/medwind/actions/workflows/ci.yml/badge.svg)](https://github.com/mohamedhajbi/medwind/actions/workflows/ci.yml)

An animated wind forecast map of the Mediterranean, using open data from NOAA.

**Status:** early development. The project setup is done; the map and wind data are not there yet.

## Stack

- **Backend:** Rust, axum, tokio
- **Frontend:** TypeScript, Vite; MapLibre and deck.gl are planned for the map

## Run it

With [Docker](https://docs.docker.com/get-docker/):

```sh
docker compose up --build
```

- Frontend: http://localhost:5173
- Backend health check: http://localhost:3000/health

## Develop

You need [Rust](https://rustup.rs) and Node.js 22.12 or later. Run each part in its own terminal.

```sh
cd backend
cargo run
```

```sh
cd frontend
npm install
npm run dev
```

Before opening a pull request, run the same checks as CI:

```sh
cd backend
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

```sh
cd frontend
npm run build
```

## Data

The wind data will come from the [Global Forecast System (GFS)](https://registry.opendata.aws/noaa-gfs-bdp-pds/), produced by NOAA, the US National Oceanic and Atmospheric Administration. NOAA does not endorse this project.

## License

[MIT](LICENSE)
