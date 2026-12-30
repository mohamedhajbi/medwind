// The time slider with its play button.

const MS_PER_STEP = 1500;

interface TimelineOptions {
  steps: number;
  start: number;
  /** The text for a step, like "Mon 19:00". */
  label: (step: number) => string;
  /** Called for every new step. Playing waits until it is done. */
  onSelect: (step: number) => Promise<void>;
}

export function startTimeline({ steps, start, label, onSelect }: TimelineOptions): void {
  const bar = find<HTMLElement>("timeline");
  const button = find<HTMLButtonElement>("play");
  const slider = find<HTMLInputElement>("slider");
  const time = find<HTMLElement>("slider-time");

  let step = start;
  // Changes at every play or pause, so an old playing loop knows it must stop.
  let playId = 0;
  let isPlaying = false;

  function select(newStep: number): Promise<void> {
    step = newStep;
    slider.value = String(step);
    slider.setAttribute("aria-valuetext", label(step));
    time.textContent = label(step);
    return onSelect(step);
  }

  function setPlaying(playing: boolean): void {
    playId += 1;
    isPlaying = playing;
    button.classList.toggle("playing", playing);
    button.setAttribute("aria-label", playing ? "Pause" : "Play");
    if (playing) {
      void play(playId);
    }
  }

  async function play(id: number): Promise<void> {
    while (id === playId) {
      // After the last step, start again from the first one.
      await Promise.all([select((step + 1) % steps), wait(MS_PER_STEP)]);
    }
  }

  slider.max = String(steps - 1);
  slider.addEventListener("input", () => {
    setPlaying(false);
    void select(Number(slider.value));
  });
  button.addEventListener("click", () => setPlaying(!isPlaying));

  bar.hidden = false;
  void select(start);
}

function wait(ms: number): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

function find<T extends HTMLElement>(id: string): T {
  const element = document.getElementById(id);
  if (!element) {
    throw new Error(`#${id} is missing from index.html`);
  }
  return element as T;
}
