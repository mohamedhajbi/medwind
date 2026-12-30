# MedWind

[![CI](https://github.com/mohamedhajbi/medwind/actions/workflows/ci.yml/badge.svg)](https://github.com/mohamedhajbi/medwind/actions/workflows/ci.yml)

An animated wind forecast map of the Mediterranean, using open data from NOAA.

**Status:** early development. The map shows the moving wind over the next 48 hours with a time slider, and a click gives the wind at any place.

## Stack

- **Backend:** Rust, axum, tokio
- **Frontend:** TypeScript, Vite; MapLibre for the map, deck.gl and [maplibre-gl-wind](https://github.com/geoql/maplibre-gl-wind) for the moving wind

## Run it

You need [Rust](https://rustup.rs) and [Docker](https://docs.docker.com/get-docker/).

First, download the newest forecast, about 32 MB from NOAA. Run this again whenever you want a newer one.

```sh
cd backend
cargo run --bin ingest
cd ..
```

Then start the app:

```sh
docker compose up --build
```

- Frontend: http://localhost:5173
- Backend: http://localhost:3000 (the frontend also reaches it at `/api`)

## API

| Endpoint | Returns |
|---|---|
| `GET /health` | Status and version |
| `GET /runs/latest` | The latest complete run and its forecast hours |
| `GET /wind/{run}/{hour}.png` | Wind image: U in red, V in green |
| `GET /wind/{run}/{hour}.json` | Its times, area, size, and minimum and maximum |
| `GET /wind/point?lat=&lon=&hour=` | Wind speed and direction at one place, from the latest run |

The direction is where the wind comes from, in degrees: 0 is north, 90 is east.

To turn a colour level (0 to 255) back into m/s: `min + level / 255 * (max - min)`.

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

The wind data comes from the [Global Forecast System (GFS)](https://registry.opendata.aws/noaa-gfs-bdp-pds/), produced by NOAA, the US National Oceanic and Atmospheric Administration. NOAA does not endorse this project.

The background map is from [OpenFreeMap](https://openfreemap.org), © [OpenMapTiles](https://www.openmaptiles.org/), with data from [OpenStreetMap](https://www.openstreetmap.org/copyright).

## License

[MIT](LICENSE)
