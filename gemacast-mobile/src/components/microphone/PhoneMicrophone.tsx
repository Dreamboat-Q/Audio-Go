import { useEffect, useMemo, useState } from 'react';
import { Mic, MicOff } from 'lucide-react';
import { Status, hasLiveSession } from '../../core/types';
import { tauriBridge } from '../../core/tauri-bridge';
import { useAppStore } from '../../stores/app-store';

type MicState = {
  permission: string;
  active: boolean;
  peakDb: number;
  rmsDb: number;
  error: string | null;
  noiseSuppression: boolean;
  agc: boolean;
  aec: boolean;
};

const INITIAL_STATE: MicState = {
  permission: 'UNKNOWN',
  active: false,
  peakDb: -96,
  rmsDb: -96,
  error: null,
  noiseSuppression: false,
  agc: false,
  aec: false,
};

function dbPercent(value: number): number {
  return Math.max(0, Math.min(100, ((value + 60) / 60) * 100));
}

export function PhoneMicrophone() {
  const status = useAppStore((state) => state.status);
  const streamer = useAppStore((state) => state.connectedStreamer);
  const [mic, setMic] = useState(INITIAL_STATE);
  const [busy, setBusy] = useState(false);
  const [message, setMessage] = useState<string | null>(null);
  const [gainDb, setGainDb] = useState(0);
  const [limiter, setLimiter] = useState(true);
  const [noiseSuppression, setNoiseSuppression] = useState(true);
  const [agc, setAgc] = useState(false);
  const [aec, setAec] = useState(false);
  const [inputSource, setInputSource] = useState('MIC');

  const host = useMemo(() => {
    if (!streamer?.addr) return null;
    try {
      return new URL(`tcp://${streamer.addr}`).hostname;
    } catch {
      return null;
    }
  }, [streamer?.addr]);

  useEffect(() => {
    if (!hasLiveSession(status) && !mic.active) return;
    let mounted = true;
    const refresh = async () => {
      try {
        const next = await tauriBridge.getMicrophoneCaptureState();
        if (mounted) {
          setMic(next);
          if (next.active) setMessage(null);
        }
      } catch {
        // A non-Android preview or an app version without the native bridge
        // should not break the normal PC-to-phone playback UI.
      }
    };
    void refresh();
    const interval = window.setInterval(() => void refresh(), 500);
    return () => {
      mounted = false;
      window.clearInterval(interval);
    };
  }, [status, mic.active]);

  if (!hasLiveSession(status) && !mic.active) return null;

  const toggle = async () => {
    setBusy(true);
    setMessage(null);
    try {
      if (mic.active) {
        await tauriBridge.stopMicrophoneCapture();
        setMic((current) => ({ ...current, active: false, peakDb: -96, rmsDb: -96 }));
        return;
      }
      if (!host) throw new Error('Could not determine the connected PC address');

      let permission = mic.permission;
      if (permission !== 'GRANTED') {
        permission = await tauriBridge.requestMicrophonePermission();
        if (permission === 'PENDING') {
          for (let attempt = 0; attempt < 300; attempt += 1) {
            await new Promise((resolve) => window.setTimeout(resolve, 100));
            const state = await tauriBridge.getMicrophoneCaptureState();
            permission = state.permission;
            setMic(state);
            if (permission !== 'PENDING') break;
          }
        }
      }
      if (permission !== 'GRANTED') {
        throw new Error(
          permission === 'PENDING'
            ? 'Microphone permission request is still pending'
            : 'Microphone permission was denied. Allow it in Android app settings.',
        );
      }

      await tauriBridge.startMicrophoneCapture({
        host,
        port: 17878,
        gainDb,
        limiter,
        noiseSuppression,
        agc,
        aec,
        inputSource,
      });
      setMessage('Connecting to PC microphone input…');
    } catch (error) {
      setMessage(error instanceof Error ? error.message : String(error));
    } finally {
      setBusy(false);
    }
  };

  const active = mic.active;
  const peak = dbPercent(mic.peakDb);
  const rms = dbPercent(mic.rmsDb);
  const nearClipping = mic.peakDb >= -1;
  const activeEffects = [
    mic.noiseSuppression ? 'NS' : null,
    mic.agc ? 'AGC' : null,
    mic.aec ? 'AEC' : null,
  ]
    .filter(Boolean)
    .join(' · ');

  return (
    <section
      aria-label="Phone microphone"
      className="surface-card flex flex-col gap-3 rounded-lg px-4 py-3"
    >
      <div className="flex items-center justify-between gap-3">
        <div className="min-w-0">
          <div className="text-sm font-semibold">Phone microphone</div>
          <div className="text-xs text-muted-foreground">
            {active
              ? mic.error
                ? 'Reconnecting to PC…'
                : 'Sending microphone audio to the PC'
              : 'Use the phone as a PC microphone'}
          </div>
        </div>
        <button
          type="button"
          onClick={() => void toggle()}
          disabled={busy || (!active && (!host || status === Status.Reconnecting))}
          className="inline-flex shrink-0 items-center gap-2 rounded-md bg-primary px-3 py-2 text-sm font-medium text-primary-foreground disabled:opacity-50"
        >
          {active ? <MicOff size={16} /> : <Mic size={16} />}
          {busy ? 'Please wait…' : active ? 'Stop mic' : 'Start mic'}
        </button>
      </div>

      {active && (
        <div className="flex flex-col gap-2" aria-label="Microphone input levels">
          <div className="flex items-center gap-2 text-xs">
            <span className="w-10 text-muted-foreground">RMS</span>
            <div className="h-1.5 flex-1 overflow-hidden rounded-full bg-muted">
              <div className="h-full rounded-full bg-status-ok" style={{ width: `${rms}%` }} />
            </div>
            <span className="w-12 text-right tabular-nums">{mic.rmsDb.toFixed(0)} dB</span>
          </div>
          <div className="flex items-center gap-2 text-xs">
            <span className="w-10 text-muted-foreground">Peak</span>
            <div className="h-1.5 flex-1 overflow-hidden rounded-full bg-muted">
              <div
                className={`h-full rounded-full ${nearClipping ? 'bg-status-lost' : 'bg-status-warn'}`}
                style={{ width: `${peak}%` }}
              />
            </div>
            <span className="w-12 text-right tabular-nums">{mic.peakDb.toFixed(0)} dB</span>
          </div>
          {nearClipping && (
            <p role="status" className="text-[11px] font-medium text-status-lost">
              Near clipping — reduce input gain or change the microphone source
            </p>
          )}
        </div>
      )}

      <details className="rounded-md border border-border/60 px-3 py-2">
        <summary className="cursor-pointer text-xs font-medium text-muted-foreground">
          Microphone processing
        </summary>
        <div className="mt-3 flex flex-col gap-3">
          <label className="flex items-center justify-between gap-3 text-xs">
            <span>Input gain</span>
            <span className="tabular-nums">
              {gainDb > 0 ? '+' : ''}
              {gainDb} dB
            </span>
          </label>
          <input
            aria-label="Microphone input gain"
            type="range"
            min={-24}
            max={12}
            step={1}
            value={gainDb}
            disabled={active || busy}
            onChange={(event) => setGainDb(Number(event.currentTarget.value))}
            className="w-full accent-primary disabled:opacity-50"
          />
          <label className="flex items-center justify-between gap-3 text-xs">
            <span>Limiter</span>
            <input
              type="checkbox"
              checked={limiter}
              disabled={active || busy}
              onChange={(event) => setLimiter(event.currentTarget.checked)}
            />
          </label>
          <label className="flex items-center justify-between gap-3 text-xs">
            <span>Noise suppression (Android effect)</span>
            <input
              type="checkbox"
              checked={noiseSuppression}
              disabled={active || busy}
              onChange={(event) => setNoiseSuppression(event.currentTarget.checked)}
            />
          </label>
          <label className="flex items-center justify-between gap-3 text-xs">
            <span>Automatic gain control (Android effect)</span>
            <input
              type="checkbox"
              checked={agc}
              disabled={active || busy}
              onChange={(event) => setAgc(event.currentTarget.checked)}
            />
          </label>
          <label className="flex items-center justify-between gap-3 text-xs">
            <span>Echo cancellation (Android effect)</span>
            <input
              type="checkbox"
              checked={aec}
              disabled={active || busy}
              onChange={(event) => setAec(event.currentTarget.checked)}
            />
          </label>
          <label className="flex items-center justify-between gap-3 text-xs">
            <span>Input source</span>
            <select
              aria-label="Microphone input source"
              value={inputSource}
              disabled={active || busy}
              onChange={(event) => setInputSource(event.currentTarget.value)}
              className="rounded border border-border bg-background px-2 py-1"
            >
              <option value="MIC">Standard microphone</option>
              <option value="VOICE_COMMUNICATION">Voice communication</option>
              <option value="VOICE_RECOGNITION">Voice recognition</option>
              <option value="CAMCORDER">Camcorder</option>
              <option value="UNPROCESSED">Unprocessed</option>
            </select>
          </label>
          <p className="text-[11px] text-muted-foreground">
            Active Android effects: {activeEffects || 'none reported'}
          </p>
          <p className="text-[11px] text-muted-foreground">
            Android noise suppression, AGC and AEC are device-dependent. Unsupported effects are
            skipped.
          </p>
        </div>
      </details>

      {(message || mic.error) && (
        <p role="status" className="text-xs text-status-warn">
          {mic.error ?? message}
        </p>
      )}
    </section>
  );
}
