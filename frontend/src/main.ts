import type { Map } from "maplibre-gl";
import { fetchLatestRun, type LatestRun } from "./api";
import { cssGradient } from "./colors";
import { closestHour, formatShortTime, formatTime, isOutOfDate, validTime } from "./format";
import { loadFrame } from "./frames";
import { createMap } from "./map";
import { WindPopup } from "./popup";
import { measureFramesPerSecond } from "./speed";
import "./style.css";
import { startTimeline } from "./timeline";
import type { WindView } from "./wind";

const SLOW = 20; // frames per second

async function start(): Promise<void> {
  document.getElementById("legend-colors")?.style.setProperty("background", cssGradient());
  const map = createMap("map");
  const mapIsReady = new Promise<void>((resolve) => map.once("load", () => resolve()));

  let latest: LatestRun;
  try {
    latest = await fetchLatestRun();
  } catch (error) {
    console.error(error);
    setText("forecast", "The forecast is not available right now.");
    return;
  }
  const { run, run_time: runTime, forecast_hours: hours } = latest;

  const now = new Date();
  const lastTime = validTime(runTime, hours[hours.length - 1]);
  const warning = isOutOfDate(lastTime, now) ? " (out of date)" : "";
  setText("run", `NOAA GFS model run: ${formatTime(new Date(runTime), "UTC")}${warning}`);

  let hour = closestHour(runTime, hours, now);
  let view: WindView | undefined;
  const popup = new WindPopup(map, hour);

  // The particles, the date and the popup always follow the same hour.
  async function showHour(newHour: number): Promise<void> {
    hour = newHour;
    setText("forecast", `Forecast for ${formatTime(validTime(runTime, hour))}`);
    popup.setHour(hour);
    await showWind();
  }

  async function showWind(): Promise<void> {
    if (!view) {
      return;
    }
    const wanted = hour;
    try {
      const frame = await loadFrame(run, wanted);
      // The visitor may have moved the slider while this hour was loading.
      if (wanted === hour) {
        view.show(frame);
        setText("note", "");
      }
    } catch (error) {
      console.error(error);
      if (wanted === hour) {
        // No particles is better than the particles of another hour.
        view.hide();
        setText("note", "The animation is not available for this hour.");
      }
    }
  }

  startTimeline({
    steps: hours.length,
    start: hours.indexOf(hour),
    label: (step) => formatShortTime(validTime(runTime, hours[step])),
    onSelect: (step) => showHour(hours[step]),
  });

  if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) {
    setText("note", "The animation is off, as your device asks. Click the map to see the wind.");
    return;
  }

  await mapIsReady;
  view = await createWindView(map);
  if (!view) {
    setText("note", "The animation is not available. Click the map to see the wind.");
    return;
  }
  await showWind();
  await loadOtherHours(run, hours);
  if (!(await adaptToDevice(view))) {
    view = undefined;
    setText("note", "This device is too slow for the animation. Click the map to see the wind.");
  }
}

/** Loaded separately, so the map does not have to wait for the particle code. */
async function createWindView(map: Map): Promise<WindView | undefined> {
  try {
    const { WindView } = await import("./wind");
    return new WindView(map);
  } catch (error) {
    console.error(error);
    return undefined;
  }
}

/** Loads every hour in advance, about 0.4 MB in total, so the slider answers at once. */
async function loadOtherHours(run: string, hours: number[]): Promise<void> {
  for (const hour of hours) {
    // An hour that fails is tried again when the visitor selects it.
    await loadFrame(run, hour).catch(() => undefined);
  }
}

/** Uses fewer particles on a slow device. Returns false when even that is too slow. */
async function adaptToDevice(view: WindView): Promise<boolean> {
  for (;;) {
    const framesPerSecond = await measureFramesPerSecond();
    if (framesPerSecond === null || framesPerSecond >= SLOW) {
      return true;
    }
    if (!view.useFewerParticles()) {
      view.hide();
      return false;
    }
  }
}

function setText(id: string, text: string): void {
  const element = document.getElementById(id);
  if (element) {
    element.textContent = text;
  }
}

void start();
