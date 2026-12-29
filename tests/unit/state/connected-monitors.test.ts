import { describe, expect, test } from "bun:test";
import { ConnectedMonitors } from "../../../src/state/connected-monitors.svelte";
import { FakeBackend } from "../support/fake-backend";
import { inventMonitor } from "../support/monitors";

describe("Given a known monitor", () => {
  test("When looking again fails, Then it stays and the reason is known until it works again", async () => {
    const backend = new FakeBackend();
    backend.desktop = { monitors: [inventMonitor("A")], isCertain: true };
    const answers = [
      () => Promise.resolve(backend.desktop),
      () => Promise.reject(new Error("No answer.")),
      () => Promise.resolve(backend.desktop),
    ];
    const monitors = new ConnectedMonitors({ describeDesktop: () => answers.shift()?.() ?? backend.describeDesktop() });

    await monitors.look();
    expect(monitors.failure).toBeUndefined();
    await monitors.look();
    expect(monitors.failure).toBeString();
    expect(monitors.desktop?.monitors).toHaveLength(1);
    await monitors.look();
    expect(monitors.failure).toBeUndefined();
  });
});
