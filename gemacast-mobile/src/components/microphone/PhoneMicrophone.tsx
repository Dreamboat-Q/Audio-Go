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
};

const INITIAL_STATE: MicState = {
  permission: 'UNKNOWN',
  active: false,
  peakDb: -96,
  rmsDb: -96,
  error: null,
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

  const host = useMemo(() => {
    if (!streamer?.addr) return null;
    try {
      return new URL(`tcp://${streamer.addr}`).hostname;
    } catch {
      return null;
    }
  }, [streamer?.addr]);

  useEffect(() => {
    if (!hasLiveSession(status)) return;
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
  }, [status]);

  if (!hasLiveSession(status)) return null;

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

      await tauriBridge.startMicrophoneCapture({ host, port: 17878 });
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

  return (
    <section
      aria-label="Phone microphone"
      className="surface-card flex flex-col gap-3 rounded-lg px-4 py-3"
    >
      <div className="flex items-center justify-between gap-3">
        <div className="min-w-0">
          <div className="text-sm font-semibold">Phone microphone</div>
          <div className="text-xs text-muted-foreground">
            {active ? 'Sending microphone audio to the PC' : 'Use the phone as a PC microphone'}
          </div>
        </div>
        <button
          type="button"
          onClick={() => void toggle()}
          disabled={busy || !host || status === Status.Reconnecting}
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
              <div className="h-full rounded-full bg-status-warn" style={{ width: `${peak}%` }} />
            </div>
            <span className="w-12 text-right tabular-nums">{mic.peakDb.toFixed(0)} dB</span>
          </div>
        </div>
      )}

      {(message || mic.error) && (
        <p role="status" className="text-xs text-status-warn">
          {mic.error ?? message}
        </p>
      )}
    </section>
  );
}
