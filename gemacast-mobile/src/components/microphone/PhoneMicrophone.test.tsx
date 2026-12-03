import { beforeEach, describe, expect, it } from 'bun:test';
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import {
  setupInvokeMock,
  makeDeviceInfo,
  makeDiscoveredStreamer,
  invokeCalls,
} from '../../__tests__/setup';
import { Status } from '../../core/types';
import { useAppStore } from '../../stores/app-store';
import { PhoneMicrophone } from './PhoneMicrophone';

beforeEach(() => {
  cleanup();
  localStorage.clear();
  setupInvokeMock({
    request_microphone_permission: 'GRANTED',
    get_microphone_capture_state: {
      permission: 'GRANTED',
      active: false,
      peakDb: -96,
      rmsDb: -96,
      error: null,
      noiseSuppression: false,
      agc: false,
      aec: false,
    },
    start_microphone_capture: undefined,
  });
  useAppStore.getState().init(makeDeviceInfo());
});

describe('PhoneMicrophone', () => {
  it('stays hidden without a live PC connection', () => {
    useAppStore.getState().setStatus(Status.Idle);
    render(<PhoneMicrophone />);
    expect(screen.queryByLabelText('Phone microphone')).toBeNull();
  });



  it('shows the reconnecting state while microphone capture stays active', async () => {
    setupInvokeMock({
      get_microphone_capture_state: {
        permission: 'GRANTED',
        active: true,
        peakDb: -12,
        rmsDb: -24,
        error: 'PC connection unavailable; retrying…',
        noiseSuppression: true,
        agc: false,
        aec: false,
      },
    });
    useAppStore.getState().setConnectedStreamer(makeDiscoveredStreamer());
    useAppStore.getState().setStatus(Status.Connected);
    render(<PhoneMicrophone />);

    expect(await screen.findByText('Reconnecting to PC…')).toBeTruthy();
    expect(screen.getByText('PC connection unavailable; retrying…')).toBeTruthy();
  });

  it('warns when the raw microphone peak approaches full scale', async () => {
    setupInvokeMock({
      get_microphone_capture_state: {
        permission: 'GRANTED',
        active: true,
        peakDb: -0.2,
        rmsDb: -18,
        error: null,
        noiseSuppression: true,
        agc: false,
        aec: false,
      },
    });
    useAppStore.getState().setConnectedStreamer(makeDiscoveredStreamer());
    useAppStore.getState().setStatus(Status.Connected);
    render(<PhoneMicrophone />);

    expect(await screen.findByText(/Near clipping/)).toBeTruthy();
  });

  it('starts capture against the connected PC after permission is granted', async () => {
    useAppStore.getState().setConnectedStreamer(makeDiscoveredStreamer());
    useAppStore.getState().setStatus(Status.Connected);
    render(<PhoneMicrophone />);

    fireEvent.click(await screen.findByRole('button', { name: 'Start mic' }));

    await waitFor(() => {
      expect(invokeCalls.some((call) => call.cmd === 'start_microphone_capture')).toBe(true);
    });
    const startCall = invokeCalls.find((call) => call.cmd === 'start_microphone_capture');
    expect(startCall?.args).toEqual({
      host: '192.168.1.10',
      port: 17878,
      gainDb: 0,
      limiter: true,
      noiseSuppression: true,
      agc: false,
      aec: false,
      inputSource: 'MIC',
    });
  });
});
