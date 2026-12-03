export function validLatencyMs(value: number | null): number | null {
  return value !== null && Number.isFinite(value) && value >= 0 ? value : null;
}

export function latencyPolylinePoints(values: number[]): string {
  const samples = values.filter((value) => validLatencyMs(value) !== null);
  if (samples.length < 2) return '';

  const minimum = Math.min(...samples);
  const maximum = Math.max(...samples);
  const spread = Math.max(8, maximum - minimum);
  return samples
    .map((value, index) => {
      const x = (index / (samples.length - 1)) * 120;
      const y = 26 - ((value - minimum) / spread) * 22;
      return `${x.toFixed(1)},${y.toFixed(1)}`;
    })
    .join(' ');
}
