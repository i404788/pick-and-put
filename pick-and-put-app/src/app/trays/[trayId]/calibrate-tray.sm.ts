import { assign, setup } from "xstate";
import type { Align, CaptureArgs, ImageEntry, PnpError, Tray } from "@/bindings";
import { type Api, unwrap } from "@/lib/api";
import { assignPartial } from "@/lib/partial-assign";
import { makeActors } from "@/lib/state-machines/make-actors";
import { ulid } from "ulid";

export function getTraySlotPos(tray: Tray, nr: number): { x: number; y: number } {
  const { slotCountY, slotDeltaX, slotDeltaY, lastUsedX, lastUsedY } = tray;

  const slotY = nr % slotCountY;
  const slotX = (nr - slotY) / slotCountY;

  const x = lastUsedX + slotX * slotDeltaX;
  const y = lastUsedY + slotY * slotDeltaY;

  return { x, y };
}

export default setup({
  types: {
    input: {} as {
      api: Api;
      trayId?: string;
    },

    context: {} as {
      api: Api;
      tray: Tray;
      saved: boolean;
      error?: PnpError;
      trayId?: string;
      imageRef?: ImageEntry;
      cArgs: CaptureArgs;
      assignTo?: "empty" | "filled";

      position: {
        x: number
        y: number
      }

      testing: {
        pickupNr: number;
        placedownNr: number;
        nozzleId: number;
      };
    },
  },

  actions: {
    setTray: assign({
      saved: false,
      tray: ({ context, event }) => assignPartial(context.tray, event),
    }),
    setTesting: assign({
      testing: ({ context, event }) => assignPartial(context.testing, event),
    }),
  },

  actors: makeActors({
    async save(api: Api, tray: Tray) {
      return api.db.trays.set.mutate(tray.id, tray).then(unwrap);
    },
    async load(api: Api, trayId?: string) {
      return trayId ? api.db.trays.get.query(trayId).then(unwrap) : null;
    },
    async headMoveTo(api: Api, x: number, y: number, align: Align = "CamLeft") {
      await api.head.moveToWait.mutate({ align, x, y }).then(unwrap);
    },
    async captureLeftCam(api: Api, cArgs: CaptureArgs) {
      return api.camera.capture.query("Left", cArgs).then(unwrap);
    },
    async captureNozzle(api: Api, nozzle: number, cArgs: CaptureArgs) {
      return api.camera.captureNozzle.query(nozzle, "Back", cArgs).then(unwrap);
    },

    async nozzleMoveTo(api: Api, id: number, position: number) {
      return api.nozzle.moveTo.mutate({ id, position }).then(unwrap);
    },
    async pickUp(
      api: Api,
      nozzleId: number,
      trayId: string,
      slotNr: number,
      startX: number,
      startY: number,
    ) {
      return api.pickup
        .mutate(nozzleId, { from: "Tray", slotNr, trayId, startX, startY })
        .then(unwrap);
    },

    async placeDown(api: Api, nozzleId: number, x: number, y: number, z: number) {
      return api.placedown
        .mutate(nozzleId, {
          to: "Place",
          rotation: 0,
          x,
          y,
          z,
        })
        .then(unwrap);
    },

    async wasteNozzle(api: Api, nozzleId: number) {
      return api.placedown.mutate(nozzleId, { to: "Waste" }).then(unwrap);
    },
    async dropNozzle(api: Api, nozzleId: number) {
      return api.nozzle.action.mutate(nozzleId, "Blow").then(unwrap);
    },

    async nozzlesHome(api: Api) {
      await api.nozzle.reset.mutate();
    },
  }),
}).createMachine({
  /** @xstate-layout N4IgpgJg5mDOIC5QGMCGAbAlgIwE6oBcwAVfATwGJkBBXKWAbQAYBdRUABwHtZMDMuAO3YgAHogCMATgDsUgHQSALAA4ArExlK1agGwy1SgDQgyiAEzKAzPPUS5SpRPMbzAXzcm0WPIRLkKWFQANzBmNiQQbl5+IRFxBH0TMwRzJiZ5bSsJFXNzXQ01XJkPLwwcfCJSVEpYMAJ5Ilh+QShwkWi+AWFIhOldJUzLFRUtXRddKzVkyXdPEG8Kv2ra+sbydsjO2J7QPtkbZRUlfSV08xkVXRnU8ysFFSYlKSkrx80pK1KF8t8q8nk6C4qAgmFaFAgQjA8jBwS4AGtoYs-v4aoDgaDWghYVw0DtwptODwunFehZzIMpExxtplEwcnorDcrEwFDIZAUrGd2cpLN9kZVUWR5AALLgAWzAFCaBEJUWJO3iiFGN3s0nk5hGrxGanuTE1-N+gpWoolUoFfgAWnLtt0lQgThkskcZEx7topMZTIhdCobGkWS97I4rOzDT5jQCxZKqEa-AANACaNoVdrJDsemV1LrdnrUnpujgk8ld2SUVimhi5anDS3+aKCwTBUAhUJhgjhiPkFvrwsbzexHdxhG6BNYHVTpL2iCsKgUaku1npzk9TO9CHsCjyBWeugkVj3F1rKJNPebSelcFl462k92Ykk+ZUJYKe79zis5k+qqUrvkAyYfNVBeQxjmPSM0TPVok3kcUuFBAAzMhmwoODQhTGI02nBAWWfX0tBeKQ1AkCR6VVNJi03X0ngrEYTnA5YASgqAYLgxDkPBXB6lwMgMJJe8Elw-9RmeECSLI9d93LeQpC-XRXnLe4CIY3tuzjFoWMTWD4MwJCULqBoZWbPjFXTfdzHkbIXDVaxdAKKQfypTIWS0UNPyuFShTUiMR2grS2N0jiWwM9YahMrCHw3Jx5Fzal6VdaldH1VV3UydlfXkz5q08091PPfydL0zj6lQREAFFxQ4AheJvIlMKnSKhPw0SiPEiRVSKGwK3zT8SPLUZdBypi8r87T2JQriCFKsAADEAFd0HQcKGsEpg8JEwjiNI9rJNUGRLNyUZdS0UZ8iGyCRs07Sm3BSFBGhHEux7LzmNYrgbqgQc4TxUdWGWgTEBOksGVkHQuUAmRyP1f85H0NJqRkfI5jKHzVNerS0CqubcBQu6HqHJ71Jey6YMxghsYHHEfqEMcIjq-j7SBmQQYMXUzgXVU3V0DU3VIqYTlnc7hXRtSsZx8EwFwXAuFweQOHQQgEJl8VvLrYnUfy0XyfFz6qZHGm-tq+V6oBjdpBsAipAkAZf0eWdVWkZ8D1kT1LGyOypCF1W-k1ybptbe7207JEidyjXRr9xEvuHfFDbp42GfTJqNrE7aUs9IYpB3Fwv0uL55mesO619krEQoSXpdl+XFeV72IOFkmtMjsBo+pwRaYnE3GdUYH1FBtmIcc4tZ01D3f2Z+4vZFsmKdaGbUEwdBIECep-vtXk1BLFRnFZfQD2tlQHfyTJPmUItnieGsC9D4bw6umedfnxfl8mni17MlkuvzTUuSmSZNAdr+Ww8k-R+k9NbUMXsjKtBhBAJeFAOCYGQPCAAqhwd+2EJjD3LHnd0qhpiSQKMWESIx6SyVyJ+KBV5mxyyQYiCAaCKAAHdUDNDCEbW0K1JBZRfHofcxEkqOEPpJAw+1QxqEsM4Z4zgwLX1Rl5aBUBaHIMgIw6uyAwAABEuBMPbhwu868eEcj4VMa2TxVCqiIbYE6jxpCajuMjH48iTSKOUfQxhEBpboP0V3MyRjXz8LMUIjqJxLInSLLJAYR45FqxcdQmBD9mwADkuAAC9UnwLxkHBEIdnEAlcYk1oKT0lL1bvrPRLAMGRU1M8Xh+hxiAVDAAySs5h4KSOBWeGSgqHNBoYUqAxSMlSgrjLOWCsCBK1wCrQu+T4lKP6YM0petY6VJ8YnbCn4tDyEMJlXIAZJg-h0P+Fw6QKxc2eD0jSWtZ5QCfkvCAFBX41Xjpw02FYtm8wPPU44KpdqAUUBSOcIECh+hKDEk8szekwJYVClsWTHq5NiZCq5MKNJlJWVUhIeQRjbOyNkdQy4BjXBEUUaxxEvwQ0+J7cF9dGhzLGagZAzZtG6IDvjYOddGJolceo5lOjBDot+qsl5Bj0zYufNmfFGgSJEssbqMJzxtASKzkRMFKMkXcvpYg5BzYPFtgRZy1SPK6G6o4IKg2wrO7rOqccNkr4ORpGOs0lI1t5WhkVToOSqrLk0M8VwDgiDbr6oJoiiFmrYXyD9QGymQ424d1vL4zBmoJV4oZISk4IT9obVZMq4iEip6XUtNdZsxAuAAAU6FzQ4Gy7JhM8kXTvkWtCJby2VrNcsoVmKZx5Espqa2SUcjbyIjcCiGQ7CPDsPofMBbG3XTAIsrR-Ka0GpmQ24urQm3vXnWkoZLKBUdotV2nCPb3L9vpCMaQBCXVXDEa8SYEgFxFD3INGlXKG6zoCkVYKawCAbDWaZDZJ6+12XPUOq93DlC2DvZcekvV87qrDe+9dUBLQUGjOwkVibIocgeH2ukcgXLmFVJ8DIzgJGAX1LvaQXswCiC6EGwOK6b5olo-R3WsbynxvpgByKD7Xh1JyFZT835JKaAsnOP0+hpDpEPDO5DF50NHr48+Yxb4hNfjXC66QlFVAHicEoE5XIfXgkU-+iKgkPbOVZk4NUdxwMbj4YoA8lxtDbxkMJjw8xBDwTgCIVdKRuPmckMSlIc4ZKSoo-zcYjj-PohBM2K1PGEhJHXEJU5zg7KhkItSL26HEtBZwklLeZHjr3D9Jpmc2Rtm8wMxoN0eLcuYGaPlrhCAJH7XGBoPcoYtDOEhpJF4JZeY4c+L6fNr7VL9laC102eR5zpH1HZNIdsvQuvZFmMslgtAnCzvBpxGqkM+z8jN+0xxLJkZsuWOy+YbiehU26QCokuRnGpQh2lItP1BROx-frLr8zD1AekX8dwDByaO1dZt02E3WoSBIzeuo5xnEmO5-Iv3JD2GfFRM4v85Jg8qJrfp33sKqt7oYdzBnQxEckjkDI+gs7Y-LHJCQePfJXWbkTyKxEOsiWeFoGTiMfxhaSnmIia0FzM4m+reTGNUBi2bHcyAHO+hnGLEjmnAwijuYqxuPI+1HCTFUL6QFORjNQCV5Idz+0qQ0lAo8KnLqNNQck+MO3e5umS7iRGzAcCwDm9SOPSy-U7iBj6mjjcBQLLutIXYihMXmPCmNSohhHA-cY83tbiktvkq7X3IoAigjMvW1N9cnWC6-csh7gBdkGhcjyRC5Ie48OnBJXGFnRGX5i-9IVxAcvwOYqXHyEpU6BYc8WzWl+FV5jRjF9RQl6HSWLCaG5wYJwVJVCkXrxucnYTXAHgr+yOP9aE9aoVky1oe6-fLdp3IAwXJRhEU39bTU1jVAq-1HcRwxftXwlNZfqdPN8U1pCIMpLFn8SE388hnti8o1A0zd58Cs0g5BMhhcNAVctAw8H07gFVWp-4ZV3c3s31DVmxLQ-cBhVR2QHg71pA19PhcgWcNJN0PpS0K1kEq1U9nBiMrhLIuciIvxFJ5J6DiC50F0L94DWtyMYpOsngH1Dd7BiN7AAUJFxhlB5I+pBCN0xpAo59AtWtpN-wkcQN9BmYflVRRhixXhpAB87I+5D8Dt5BWMNJy885FBWQDNHBXQJF7d0dMxHYphjg4ZHgwUPAgA */
  id: "calibrateTray",
  initial: "loading",

  context: ({ input }) => ({
    api: input.api,
    trayId: input.trayId,
    saved: false,

    position: {
      x: 30,
      y: 30
    },

    cArgs: {
      side: "Left",
      brightness_prec: 0.3,
      flash_inner: true,
      flash_middle: true,
      flash_outer: true,
    },

    testing: {
      pickupNr: 0,
      placedownNr: 1,
      nozzleId: 1,
    },

    tray: {
      id: ulid(),
      name: "",

      slotDeltaX: 0,
      slotDeltaY: 0,

      slotCountX: 0,
      slotCountY: 0,

      offsetZ: undefined,

      lastUsedX: 0,
      lastUsedY: 450,
    },
  }),

  on: {
    cArgs: {
      actions: assign({
        cArgs: ({ event }) => event.cArgs,
      }),
    },
    save: {
      target: ".saving",
      reenter: true,
      guard: ({ context: { tray } }) =>
        tray.name !== "" &&
        tray.slotCountX > 0 &&
        tray.slotCountY > 0 &&
        tray.slotDeltaX > 0 &&
        tray.slotDeltaY > 0,
    },

    "set.testing": { actions: "setTesting" },
    "set.tray": { actions: "setTray" },
  },

  states: {
    loading: {
      invoke: {
        src: "load",
        input: ({ context }) => [context.api, context.trayId],
        onDone: {
          target: "home",
          actions: assign({
            saved: true,
            tray: ({ context, event }) => event.output ?? context.tray,
          }),
        },
      },
    },

    home: {
      on: {
        test: {
          target: "testing",
          guard: ({ context }) => !!context.saved,
        },

        calibrateZ: "calibratingZ",

        calibrateXY: {
          target: "calibratingXY",
          guard: ({ context }) => context.tray.slotCountX > 0 && context.tray.slotCountY > 0,
        },
      },
    },

    hist: {
      type: "history",
    },

    saving: {
      invoke: {
        src: "save",
        input: ({ context }) => [context.api, context.tray],
        onDone: {
          target: "hist",
          actions: assign({ saved: true }),
        },
      },
    },

    calibratingXY: {
      states: {
        modifying: {
          on: {
            move: {
              target: "moving",
              reenter: true,
            },

            retry: {
              target: "capturing",
              reenter: true,
            },

            "set.testing": {
              reenter: true,
              actions: "setTesting",
            },

            "set.tray": {
              reenter: true,
              actions: "setTray",
            },

            retakeEmpty: {
              target: "retake",
              actions: assign({ assignTo: "empty" }),
            },

            retakeFull: {
              target: "retake",
              actions: assign({ assignTo: "filled" }),
            },
          },
        },

        moving: {
          invoke: [
            {
              src: "headMoveTo",
              input: ({ context }) => {
                const { x, y } = getTraySlotPos(context.tray, context.testing.pickupNr);
                return [context.api, x, y] as const;
              },
              onDone: "capturing",
            },
          ],
        },

        capturing: {
          invoke: {
            src: "captureLeftCam",
            input: ({ context }) => [context.api, context.cArgs],
            onDone: {
              target: "modifying",
              actions: assign({
                error: undefined,
                imageRef: ({ event }) => event.output,
              }),
            },
            onError: {
              target: "capturingFailed",
              actions: assign({
                error: ({ event }) => event.error as PnpError,
                imageRef: undefined,
              }),
            },
          },
        },

        retake: {
          invoke: {
            src: "captureLeftCam",
            input: ({ context }) => {
              return [context.api, context.cArgs] as const;
            },
            onDone: {
              target: "modifying",
              actions: assign({
                saved: false,
                tray: ({ context: c, event }): Tray => ({
                  ...c.tray,
                  [c.assignTo === "empty" ? "slotEmptyImage" : "slotFilledImage"]: event.output,
                }),
              }),
            },
            onError: {
              target: "capturingFailed",
              actions: assign({
                error: ({ event }) => event.error as PnpError,
                imageRef: undefined,
              }),
            },
          },
        },

        capturingFailed: {
          on: {
            set: { actions: "setTray" },
            retry: "capturing",
          },
        },
      },

      initial: "moving",

      on: {
        test: {
          target: "testing",
          guard: ({ context }) => !!context.saved,
        },

        home: "exiting",
      },
    },

    testing: {
      states: {
        idle: {
          on: {
            pickUp: "pickingUp",
          },
        },

        pickedUp: {
          on: {
            waste: "wasting",
            placeDown: "placingDown",
            drop: "dropping",
          },
        },

        capturingNozzle: {
          invoke: {
            src: "captureNozzle",
            input: ({ context }) => {
              return [context.api, context.testing.nozzleId, context.cArgs] as const;
            },
            onDone: {
              target: "pickedUp",
              actions: assign({
                imageRef: ({ event }) => event.output,
              }),
            },
            onError: {
              target: "capturingFailed",
              actions: assign({
                error: ({ event }) => event.error as PnpError,
                imageRef: undefined,
              }),
            },
          },
        },

        capturingFailed: {
          on: {
            retry: "capturingNozzle",
          },
        },

        wasting: {
          invoke: {
            src: "wasteNozzle",
            input: ({ context }) => [context.api, context.testing.nozzleId],
            onDone: "idle",
          },
        },

        placingDown: {
          invoke: {
            src: "placeDown",
            input: ({ context }) => {
              const { x, y } = getTraySlotPos(context.tray, context.testing.placedownNr);
              return [
                context.api,
                context.testing.nozzleId,
                x,
                y,
                context.tray.offsetZ ?? 0,
              ] as const;
            },
            onDone: "idle",
          },
        },

        pickingUp: {
          invoke: {
            src: "pickUp",
            input: ({ context }) =>
              [
                context.api,
                context.testing.nozzleId,
                context.tray.id,
                context.testing.pickupNr,
                context.tray.lastUsedX,
                context.tray.lastUsedY,
              ] as const,
            onDone: {
              target: "capturingNozzle",
              reenter: true,
            },
          },
        },

        dropping: {
          invoke: {
            src: "dropNozzle",
            input: ({ context }) => [context.api, context.testing.nozzleId],
            onDone: "idle",
          },
        },
      },

      initial: "idle",

      on: {
        home: {
          target: "exiting",
          reenter: true,
        },
      },
    },

    calibratingZ: {
      states: {
        movingToPickup: {
          invoke: {
            src: "headMoveTo",
            input: ({ context }) => {
              const { x, y } = getTraySlotPos(context.tray, 0);
              return [context.api, x, y, { Nozzle: 1 }] as const;
            },
            onDone: "moveNozzleDown",
          },
        },

        moveNozzleDown: {
          invoke: {
            src: "nozzleMoveTo",
            input: ({ context }) => [
              context.api,
              context.testing.nozzleId,
              context.tray.offsetZ ?? 0,
            ],
            onDone: "modifying",
          },
        },

        modifying: {
          on: {
            "set.tray": {
              actions: "setTray",
              target: "moveNozzleDown",
              reenter: true,
            },
          },
        },
      },

      initial: "movingToPickup",

      on: {
        home: "exiting",
      },
    },

    exiting: {
      invoke: {
        src: "nozzlesHome",
        input: ({ context }) => [context.api],
        onDone: "home",
      },
    },
  },
});
