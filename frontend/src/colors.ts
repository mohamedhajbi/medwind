// Wind speed colours, shared by the particles and the legend.

/** Speeds above this, in m/s, all get the last colour. */
export const MAX_SPEED = 20;

export const SPEED_COLORS: { speed: number; rgb: [number, number, number] }[] = [
  { speed: 0, rgb: [95, 179, 217] },
  { speed: 10, rgb: [253, 224, 97] },
  { speed: 20, rgb: [230, 70, 79] },
];

export function cssGradient(): string {
  const stops = SPEED_COLORS.map(
    ({ speed, rgb }) => `rgb(${rgb.join(" ")}) ${(speed / MAX_SPEED) * 100}%`,
  );
  return `linear-gradient(to right, ${stops.join(", ")})`;
}
