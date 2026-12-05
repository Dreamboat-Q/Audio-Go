const DEFAULT_COOLDOWN_MS = 750;

/**
 * Coalesces duplicate platform and native stream-disconnect notifications.
 * A route transition can be reported both by Android's device inventory callback
 * and by Oboe after the old output stream becomes unavailable.
 */
export class OutputRouteRestartCoordinator {
  private inFlight: Promise<void> | null = null;
  private lastStartedAt = Number.NEGATIVE_INFINITY;

  constructor(
    private readonly now: () => number = Date.now,
    private readonly cooldownMs = DEFAULT_COOLDOWN_MS,
  ) {}

  run(restart: () => Promise<unknown>): Promise<void> {
    if (this.inFlight) return this.inFlight;

    const startedAt = this.now();
    if (startedAt - this.lastStartedAt < this.cooldownMs) {
      return Promise.resolve();
    }

    this.lastStartedAt = startedAt;
    const task = Promise.resolve()
      .then(restart)
      .then(() => undefined)
      .finally(() => {
        if (this.inFlight === task) this.inFlight = null;
      });
    this.inFlight = task;
    return task;
  }
}
