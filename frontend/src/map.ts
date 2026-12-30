import { AttributionControl, Map, NavigationControl, setWorkerUrl } from "maplibre-gl";
import "maplibre-gl/dist/maplibre-gl.css";
import workerUrl from "maplibre-gl/dist/maplibre-gl-worker.mjs?worker&url";

// MapLibre prepares the map tiles in a background thread. Vite renames files when
// it builds, so MapLibre needs to be told where that thread's code is.
setWorkerUrl(workerUrl);

// Free background map, no key needed: https://openfreemap.org
const STYLE_URL = "https://tiles.openfreemap.org/styles/dark";

/** The area of the forecast, in degrees. */
export const AREA = { west: -10, south: 28, east: 40, north: 48 };

export function createMap(container: string): Map {
  const map = new Map({
    container,
    style: STYLE_URL,
    bounds: [AREA.west, AREA.south, AREA.east, AREA.north],
    // Leaves some space around the area, so its edges can be seen.
    maxBounds: [AREA.west - 15, AREA.south - 10, AREA.east + 15, AREA.north + 8],
    attributionControl: false,
    // Smooth lines for the wind particles.
    canvasContextAttributes: { antialias: true },
    dragRotate: false,
    pitchWithRotate: false,
    touchPitch: false,
  });
  map.touchZoomRotate.disableRotation();
  map.addControl(new NavigationControl({ showCompass: false }), "top-right");
  // MapLibre adds the credits of the background map by itself.
  map.addControl(
    new AttributionControl({ compact: false, customAttribution: "Wind forecast: NOAA GFS" }),
  );
  map.on("style.load", () => {
    adjustBackground(map);
    showAreaOutline(map);
  });
  return map;
}

/** Makes the sea and the place names easy to see, and hides region names. */
function adjustBackground(map: Map): void {
  // The style belongs to OpenFreeMap, so check that these layers still exist.
  if (map.getLayer("water")) {
    map.setPaintProperty("water", "fill-color", "#13283a");
  }
  if (map.getLayer("place_state")) {
    map.setLayoutProperty("place_state", "visibility", "none");
  }
  for (const layer of map.getStyle().layers) {
    if (layer.id.startsWith("place_")) {
      map.setPaintProperty(layer.id, "text-color", "#c3ced8");
    }
  }
}

function showAreaOutline(map: Map): void {
  const { west, south, east, north } = AREA;
  const corners = [
    [west, south],
    [east, south],
    [east, north],
    [west, north],
    [west, south],
  ];
  map.addSource("area", {
    type: "geojson",
    data: {
      type: "Feature",
      properties: {},
      geometry: { type: "LineString", coordinates: corners },
    },
  });
  map.addLayer({
    id: "area",
    type: "line",
    source: "area",
    paint: { "line-color": "#5fb3d9", "line-opacity": 0.5, "line-dasharray": [4, 3] },
  });
}

export function isInsideArea(lat: number, lon: number): boolean {
  return lat >= AREA.south && lat <= AREA.north && lon >= AREA.west && lon <= AREA.east;
}
