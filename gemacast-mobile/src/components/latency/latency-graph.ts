export function latencyPolylinePoints(values: number[]): string {
  if (values.length < 2) return '';
  const minimum = Math.min(...values);
  const maximum = Math.max(...values);
  const spread = Math.max(8, maximum - minimum);
  return values
    .map((value, index) => {
      const x = (index / (values.length - 1)) * 120;
      const y = 26 - ((value - minimum) / spread) * 22;
      return `${x.toFixed(1)},${y.toFixed(1)}`;
    })
    .join(' ');
}
