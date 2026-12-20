let ctx: AudioContext | null = null;

/** A soft two-note bell, generated so no audio files need to ship. */
export function chime() {
  ctx ??= new AudioContext();
  const now = ctx.currentTime;
  const out = ctx.createGain();
  out.gain.value = 0.18;
  out.connect(ctx.destination);
  [
    [659.25, 0],
    [987.77, 0.18],
  ].forEach(([freq, delay]) => {
    for (const [mult, level] of [[1, 1], [2.01, 0.25], [3.02, 0.08]]) {
      const osc = ctx!.createOscillator();
      const g = ctx!.createGain();
      osc.type = "sine";
      osc.frequency.value = freq * mult;
      g.gain.setValueAtTime(0, now + delay);
      g.gain.linearRampToValueAtTime(level, now + delay + 0.01);
      g.gain.exponentialRampToValueAtTime(0.0001, now + delay + 1.6);
      osc.connect(g).connect(out);
      osc.start(now + delay);
      osc.stop(now + delay + 1.7);
    }
  });
}
