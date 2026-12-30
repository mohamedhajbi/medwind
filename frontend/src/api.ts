// Calls to the backend. The types match the JSON it returns.

export interface LatestRun {
  run: string;
  run_time: string;
  forecast_hours: number[];
}

/** Describes a wind image. The positions are the centres of its outer pixels. */
export interface WindMetadata {
  width: number;
  height: number;
  west: number;
  south: number;
  east: number;
  north: number;
  min: number;
  max: number;
}

export interface WindPoint {
  speed: number;
  /** Where the wind comes from, in degrees. `null` when it is calm. */
  direction: number | null;
}

export function fetchLatestRun(): Promise<LatestRun> {
  return getJson("/api/runs/latest");
}

export function fetchWindMetadata(run: string, hour: number): Promise<WindMetadata> {
  return getJson(`/api/wind/${run}/${hour}.json`);
}

export function windImageUrl(run: string, hour: number): string {
  return `/api/wind/${run}/${hour}.png`;
}

export function fetchWindPoint(
  lat: number,
  lon: number,
  hour: number,
  signal: AbortSignal,
): Promise<WindPoint> {
  return getJson(`/api/wind/point?lat=${lat}&lon=${lon}&hour=${hour}`, signal);
}

async function getJson<T>(url: string, signal?: AbortSignal): Promise<T> {
  const response = await fetch(url, { signal });
  if (!response.ok) {
    throw new Error(`${url} answered ${response.status}`);
  }
  return response.json();
}
