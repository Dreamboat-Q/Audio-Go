import { describe, expect, it } from 'bun:test';
import { OutputRouteRestartCoordinator } from './output-route-restart-coordinator';

describe('OutputRouteRestartCoordinator', () => {
  it('coalesces Android inventory and native stream-disconnect notifications while a restart is running', async () => {
    let now = 1_000;
    let finishRestart!: () => void;
    const pendingRestart = new Promise<void>((resolve) => {
      finishRestart = resolve;
    });
    const coordinator = new OutputRouteRestartCoordinator(() => now);
    let attempts = 0;

    const first = coordinator.run(() => {
      attempts += 1;
      return pendingRestart;
    });
    const duplicate = coordinator.run(async () => {
      attempts += 1;
    });

    await Promise.resolve();
    expect(duplicate).toBe(first);
    expect(attempts).toBe(1);

    finishRestart();
    await first;

    now += 300;
    await coordinator.run(async () => {
      attempts += 1;
    });
    expect(attempts).toBe(1);

    now += 500;
    await coordinator.run(async () => {
      attempts += 1;
    });
    expect(attempts).toBe(2);
  });

  it('releases its in-flight guard after a failed restart', async () => {
    let now = 1_000;
    const coordinator = new OutputRouteRestartCoordinator(() => now, 0);

    await expect(
      coordinator.run(async () => {
        throw new Error('device is still unavailable');
      }),
    ).rejects.toThrow('device is still unavailable');

    now += 1;
    let retried = false;
    await coordinator.run(async () => {
      retried = true;
    });
    expect(retried).toBe(true);
  });
});
