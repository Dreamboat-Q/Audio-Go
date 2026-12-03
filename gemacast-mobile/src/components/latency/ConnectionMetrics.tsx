import type { Metrics } from '../../core/types';
import { Status } from '../../core/types';
import { useAppStore } from '../../stores/app-store';

function bandColor(ms: number | null, warn: number, lost: number): string {
  if (ms === null) return 'text-muted-foreground/50';
  if (ms <= warn) return 'text-status-ok';
  if (ms <= lost) return 'text-status-warn';
  return 'text-status-lost';
}

type ConnectionMetricsViewProps = {
  metrics: Metrics;
  visible: boolean;
  loopback: boolean;
  renderHelpButton?: (key: string) => React.ReactNode;
};

export function ConnectionMetricsView({
  metrics,
  visible,
  loopback,
  renderHelpButton,
}: ConnectionMetricsViewProps) {
  if (!visible) return null;

  const knownMinimum =
    metrics.bufferMs !== null && metrics.outputBufferMs !== null
      ? Math.round(metrics.bufferMs + metrics.outputBufferMs)
      : null;
  const estimatedPath =
    knownMinimum !== null && metrics.networkRttMs !== null && !loopback
      ? Math.round(knownMinimum + metrics.networkRttMs / 2)
      : null;
  const mainValue =
    estimatedPath !== null
      ? `~${estimatedPath}`
      : knownMinimum !== null
        ? `≥${knownMinimum}`
        : '--';
  const mainTone = bandColor(estimatedPath ?? knownMinimum, 50, 100);
  const mainLabel =
    estimatedPath !== null
      ? 'Path estimate'
      : knownMinimum !== null
        ? 'Known minimum'
        : 'Latency';
  const networkOneWay =
    metrics.networkRttMs === null
      ? null
      : Math.round((metrics.networkRttMs / 2) * 10) / 10;
  const phoneBufferValue = metrics.bufferMs === null ? '--' : `${metrics.bufferMs} ms`;
  const networkOneWayValue = loopback
    ? 'not measured'
    : networkOneWay === null
      ? '--'
      : `~${networkOneWay} ms`;
  const outputQueueValue =
    metrics.outputBufferMs === null ? 'unavailable' : `${metrics.outputBufferMs} ms`;
  const networkRttValue =
    metrics.networkRttMs === null ? 'n/a' : `${metrics.networkRttMs} ms`;
  const jitterValue = metrics.jitterMs === null ? '--' : `${metrics.jitterMs} ms`;

  return (
    <div
      className="mt-2.5 flex w-full flex-col gap-2 animate-[fade-in_200ms_ease-out]"
      role="group"
      aria-label="Connection metrics"
    >
      <div className="flex items-center justify-between gap-3">
        <div className="flex min-w-0 items-baseline gap-2">
          <span className={`text-[25px] font-semibold leading-none tabular-nums ${mainTone}`}>
            {mainValue}
            {mainValue !== '--' && (
              <span className="ml-1 text-[11px] font-medium text-muted-foreground">ms</span>
            )}
          </span>
          <span className="text-[10px] font-medium uppercase tracking-wider text-muted-foreground">
            {mainLabel}
          </span>
        </div>
        {renderHelpButton?.('connection-metrics')}
      </div>

      <details className="rounded-md border border-border/50 px-3 py-2">
        <summary className="cursor-pointer text-[11px] font-medium text-muted-foreground">
          Latency breakdown
        </summary>
        <div className="mt-2 grid grid-cols-2 gap-x-4 gap-y-2 text-xs">
          <div className="flex justify-between gap-2">
            <span className="text-muted-foreground">Phone buffer</span>
            <span className="tabular-nums">
              {phoneBufferValue}
            </span>
          </div>
          <div className="flex justify-between gap-2">
            <span className="text-muted-foreground">Network one-way</span>
            <span className="tabular-nums">
              {networkOneWayValue}
            </span>
          </div>
          <div className="flex justify-between gap-2">
            <span className="text-muted-foreground">Android output queue</span>
            <span className="tabular-nums">
              {outputQueueValue}
            </span>
          </div>
          <div className="flex justify-between gap-2">
            <span className="text-muted-foreground">Network RTT</span>
            <span className="tabular-nums">
              {networkRttValue}
            </span>
          </div>
          <div className="flex justify-between gap-2">
            <span className="text-muted-foreground">Jitter</span>
            <span className="tabular-nums">
              {jitterValue}
            </span>
          </div>
        </div>
        <p className="mt-2 text-[10px] leading-relaxed text-muted-foreground">
          The estimate combines phone buffer residence, half the measured round-trip time, and the
          granted Android output queue. It excludes PC capture/encoding and final DAC or Bluetooth
          latency, so it is not a calibrated ear-to-ear measurement. A ≥ value is only the sum of
          known components.
        </p>
      </details>
    </div>
  );
}

type ConnectionMetricsProps = {
  renderHelpButton?: (key: string) => React.ReactNode;
};

export function ConnectionMetrics({ renderHelpButton }: ConnectionMetricsProps = {}) {
  const metrics = useAppStore((state) => state.metrics);
  const status = useAppStore((state) => state.status);
  const loopback = useAppStore((state) => state.networkLinkPair?.effective === 'adb');
  return (
    <ConnectionMetricsView
      metrics={metrics}
      visible={[Status.Connected, Status.Playing, Status.Paused].includes(status)}
      loopback={loopback}
      renderHelpButton={renderHelpButton}
    />
  );
}
