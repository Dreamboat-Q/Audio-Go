import { describe, expect, it } from 'bun:test';
import { latencyPolylinePoints, validLatencyMs } from './latency-utils';

describe('validLatencyMs', () => {
  it('accepts finite non-negative latency readings, including zero', () => {
    expect(validLatencyMs(0)).toBe(0);
    expect(validLatencyMs(12.5)).toBe(12.5);
  });

  it.each([null, -1, Number.NaN, Number.POSITIVE_INFINITY, Number.NEGATIVE_INFINITY])(
    'rejects invalid reading %s',
    (value) => {
      expect(validLatencyMs(value)).toBeNull();
    },
  );
});

describe('latencyPolylinePoints', () => {
  it('returns no line when fewer than two valid samples remain', () => {
    expect(latencyPolylinePoints([])).toBe('');
    expect(latencyPolylinePoints([15])).toBe('');
    expect(latencyPolylinePoints([Number.NaN, -2, 15])).toBe('');
  });

  it('filters invalid samples before calculating the chart geometry', () => {
    expect(latencyPolylinePoints([10, Number.NaN, 30])).toBe('0.0,26.0 120.0,4.0');
  });

  it('keeps a flat series inside the chart bounds', () => {
    expect(latencyPolylinePoints([20, 20])).toBe('0.0,26.0 120.0,26.0');
  });
});
