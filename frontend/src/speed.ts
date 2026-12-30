// Measures how fast the page is drawn.

/** Frames per second over about 2 seconds, or `null` if the page was hidden meanwhile. */
export function measureFramesPerSecond(): Promise<number | null> {
  return new Promise((resolve) => {
    const start = performance.now();
    let frames = 0;
    let wasHidden = document.hidden;
    const count = () => {
      frames += 1;
      wasHidden ||= document.hidden;
      const elapsed = performance.now() - start;
      if (elapsed < 2000) {
        requestAnimationFrame(count);
      } else {
        // Browsers stop drawing hidden pages, so the number would mean nothing.
        resolve(wasHidden ? null : (frames / elapsed) * 1000);
      }
    };
    requestAnimationFrame(count);
  });
}
