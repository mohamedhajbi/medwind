// Small functions that turn data into text.

const COMPASS = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"];
const HOUR_IN_MS = 3_600_000;

/** The time a forecast hour is about. */
export function validTime(runTime: string, hour: number): Date {
  return new Date(Date.parse(runTime) + hour * HOUR_IN_MS);
}

/** The forecast hour that is closest to a given time. */
export function closestHour(runTime: string, hours: number[], time: Date): number {
  const distance = (hour: number) =>
    Math.abs(validTime(runTime, hour).getTime() - time.getTime());
  return hours.reduce((best, hour) => (distance(hour) < distance(best) ? hour : best));
}

/** True when the forecast is about a time more than 3 hours ago. */
export function isOutOfDate(valid: Date, now: Date): boolean {
  return now.getTime() - valid.getTime() > 3 * HOUR_IN_MS;
}

/** Uses the visitor's own time zone, unless another one is given. */
export function formatTime(time: Date, timeZone?: string): string {
  return time.toLocaleString("en-GB", {
    weekday: "short",
    day: "numeric",
    month: "short",
    hour: "2-digit",
    minute: "2-digit",
    timeZoneName: "short",
    timeZone,
  });
}

export function formatWind(speed: number, direction: number | null): string {
  if (direction === null) {
    return "Calm";
  }
  const name = COMPASS[Math.round(direction / 45) % 8];
  const kmPerHour = Math.round(speed * 3.6);
  return `${speed.toFixed(1)} m/s (${kmPerHour} km/h) from ${name}, ${direction}°`;
}

/** Like "Mon 19:00", in the visitor's own time zone. */
export function formatShortTime(time: Date): string {
  return time
    .toLocaleString("en-GB", { weekday: "short", hour: "2-digit", minute: "2-digit" })
    .replace(",", "");
}
