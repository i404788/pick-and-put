import { assign, setup } from "xstate";
import type { Align, CaptureArgs, ImageRef, PnpError, Tray } from "@/bindings";
import { type Api, unwrap } from "@/lib/api";
import { assignPartial } from "@/lib/partial-assign";
import { makeActors } from "@/lib/state-machines/make-actors";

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
      imageRef?: ImageRef;
      cArgs: CaptureArgs;
      assignTo?: "empty" | "filled";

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
      return api.db_tray_put.mutate(tray).then(unwrap);
    },
    async load(api: Api, trayId?: string) {
      return trayId ? api.db_tray_get.query(trayId).then(unwrap) : null;
    },
    async headMoveTo(api: Api, x: number, y: number, align: Align = "CamLeft") {
      await api.head_move_to_wait.mutate({ align, x, y }).then(unwrap);
    },
    async captureLeftCam(api: Api, cArgs: CaptureArgs) {
      return api.camera_capture.query("Left", cArgs).then(unwrap);
    },
    async captureNozzle(api: Api, nozzle: number, cArgs: CaptureArgs) {
      return api.camera_capture_nozzle.query(nozzle, "Back", cArgs).then(unwrap);
    },

    async nozzleMoveTo(api: Api, id: number, position: number) {
      return api.nozzle_move_to.mutate({ id, position }).then(unwrap);
    },
    async pickUp(
      api: Api,
      nozzleId: number,
      trayId: string,
      slotNr: number,
      startX: number,
      startY: number,
    ) {
      return api.pickup.mutate(nozzleId, { Tray: { trayId, slotNr, startX, startY } });
    },

    async placeDown(api: Api, nozzleId: number, x, y, z: number) {
      return api.placedown.mutate(nozzleId, { PlaceNoOffsets: { x, y, z } });
    },

    async wasteNozzle(api: Api, nozzleId: number) {
      return api.placedown.mutate(nozzleId, "Waste").then(unwrap);
    },
    async dropNozzle(api: Api, nozzleId: number) {
      return api.nozzle_action.mutate(nozzleId, "Blow").then(unwrap);
    },

    async nozzlesHome(api: Api) {
      // api.
      // api.nozzle_action
    },
  }),
}).createMachine({
  /** @xstate-layout N4IgpgJg5mDOIC5QGMCGAbAlgIwE6oBcwAVfATwGJkBBXKWAbQAYBdRUABwHtZMDMuAO3YgAHogBMAZgBsARgB0ADgDsAVnkqALDKVStagDQgyiORIC+F42ix5CJchVioAbmGZskIbr35CRcQQZFWNTBAkmJgUDKTk5AE5ZJTklNKUrGwwcfCJSVEpYMAIFIlh+QShPEV8+AWFvIOktFQU5LQSopK1IlQkjEzMpJjU2pgS5NTUlEYSErUyQWxyHfMLi0vJq71r-BtAmqSnldTUVOXlZAfDzcbaNcZSmCQk5hesl7Ps88gV0LlQEEwlQoECEYAUwNcXAA1hDlt9HAU-gCgZUEFCuGg9p5tpweHUAo0zCpZAoQhJ1KoVDIJDI1FIwoglFpFAlXlNaUo1Ew5Ex3lk7LkkWQFIJUABbYFQChlAh4nwEvaBRCyLRaGJSGaqRLNSlMhDqiQKaYs+kyKTzaQZD4I4VrMWS6VUL7CgBaCt29RVCEt7QU-T5fKpIQN3NGTD6Kj0kZUKkjCUWdtWv3FUpByaIAA0AJqepXe4kISa6BQ081XWRXA3xOnkjR8nqk+PmJOulPIlyuZ1gwQQzFwhSZkUKLvSjGCaHY+q41g1AtEg6qpQJE3RyZxtQSFpamsqVcvc3PeN9NTtNtCjuizPS3OyuDyuc7Bf7MRmDRKMsyCv0qv0g0MoorLRnMlqUh0li2u2PzIjelS5goEpcECABmZDOkh7j5n4hZLhEpLkqotJSPo0aRO0BoyEwUhli0nQpAkMxagKnyXjB17QbeOaIchmBoc6uDFLgZDYYSr5NARug0tIpFKORWgGtoMgxAk+5yMMHQdDIF4rOxQ6cfB3FIah6EgkUJRytKonKkWqkKHEdKspETBMaoYbsgocwTPI3LahoOmIg6cFQAhxl8aZMrmZsBTWbhb7FkwynURMUQtPIWhxIygwIPurT8lRvKTCkW42oKukjsFoW8fxIKCQQqBwgAohKHAECJT74jhi7xZSNFScRsnyQajGjJ0PQjEciXmJBZWBb8lVGdVEUUHVDVgAAYgArug6Cxd1El9URMktHJvIKdlaSrgkZ78joPIhPMAX2vNBkhYt3Ygr2-aTrC8LQRVr1VR9UATlOhAzqwe3iYg5w0ecSTXdIciks8lEjAGdEGKysYXE9V76WxXH6a1m24D24KQj9g7DkFgPcWgJNk+imLTkIs5eJ1Yk+rDZaJJaW5xCjEgGhln5xupZzmGqMiJlBbEA4ThnEwQpPOmAuC4FwuAKBw6CEChWsSgT5W04rb3K6rzM-azgjs-OXXQ8WRVljypzqYlRFo9ESRMc80zsrIeN6QtCirXCoIUwOf3y6bulE2HYCg1i4Ns5DHWKg7Pq9YR0kkSdQ3ZfuylzPu0xSNJ6kzaxJsvWbCEJxQ6ua9ruv64bxtzbBdOh8Ua1JzbdvPpnRY8-D-NI0L7k0ddfIpEoFpOSoQcK3HSsMyrTNQOtqCYOgkDOMUUM+upnRlqdZ4MtIcbneEW6rlNEGsokFpVzTter+b6+W1vO97xAK1CXahzDOXMizmFLLIXk6hpIJAtEoACPJNT7hZEkF4iUWJv2RJZEE2BUDIBhEfIsaoNSixcvDPUoRsq0mNNoFGpJVJnVlrNZ6WCHzSkhBAPeFAOCYHwQAVQ4IQvC-Q4j2XVBlKiIR+SURePcS4OgogyTUMvB02CoA614XCCAAiKAAHdUDlA8OnL0+0zCdDht+LQaQGQuQtDIRSlJ6zpQytRdo88VG-DURo-BkAdGt2QGAAAIlwXRttjEvmPuYr8MgrHcmGPPWQMjjQlnUgo54JFlFyxrqw8o7CeE+O0RwUEmtBHhOHnhRI1FomxJsQk+x2UzzKXNMjC010MrqA8Tkio6iv6bwAHJcAAF6DK4V9Sm0Jqb-VUWwyoFt+lDJGYnFmKcwksCET1Bi0SqwkWuucA0RxFAPVpJfRs2ksmd1FF43p0oBnDK4U3LWOs9YEANrgI2mDLkzJ6agRmNyFl737iswenMbJ4SkNuDUag0rgu5EVYW2UeijSmhMcwFxy5L3OSwz5uTZnXMqNvXe+86rCXWUEPOGpqISHiOYeexF9nqBiMivoSRkpTE6di7pCh9E4plGMqOHcsWlC+Vygx3TAU4jTsAkxjsXjTBNOCqIiVtBalgQ41cKSpjljktudlQqeVPLwdKYJoSI59nGb9AV+MvH+KNSEwQ4qIZrLKaA4R-RPyX0VSEUWqqqHSCccjVI5hYG6F1dazR0odF8qptHbJHK8nhsqAIh1qcnVSoiUWCQmzyzbP5ns31fUGznBSK8b8pVq4XL1ZyiAJSeGfUjtGy1ekvHVq4BwWtINlkStTfbF1PU3Xyuckq719Tb6pDkRcKlfIRjI11cFN0PFgbEC4AABU0ZtIpUaJkxorXOhd0ol2rvweu5NqzSWIBcdEeefsXK8nLlMRS-J7Iy05LodoJEMXMPxruzCYBbmLONYIU130t2NpXt8aU86f1-r3gBk9wKQGgvihe5QVF+g3vUqcRSZ4UO7Poje-Qs7XqQa4O4aDYBI31pAx8xtEGF2-v+eRjgcHJU9sQ2SiYGpAy8kjNMUM2Up2tG1aSBiuhqKEbNsRkyzpcH4LPYaYYl7UM8hmBh+9F1rr2ReBXFTsxxMf0k+FZ0UUCBbGdWx89CmUPXpU3e64MM5hPtgWdFTpJX5TPfuBpWYUaoyhkwQszcVDjKQ0DyI4GhZCpBrOMYutjpCZqSM-KwHxBDITgCID5rHAtmHsuApyURXJ8fCCuTygEXIkX5M-Mt1H-iAmlJl0xxYzhi2-OF38di7MIBZNEFJkQ4iMQMJkz9ek0x1aHr2slKm1wrhiWkE8YYLT+smFqbc2g3Mx1+AAC0wOUerjstytFpGlNIBgoEjrMaueMcRUiWhSC0HVmL8ZjkqLtrOrwVIl1LuyfcJE9ytFiNSjKfINIYPc13OuOYXtFg6Dlxytx8NuWygcgMsMF5qGusMOQenPPm28xFSHFTUbZVAiVl4iRC0zDW7GmjXmSOjZBVlw0p8GTzBm4BMCAEZi0X3HSLoCNBvlsFSHPFUB8fxXZDQxIWk5IZMYhzmiK32QFVAtdLHuR469zhKLoIVjjRSRZQlxX6l3LJM3PMLQUQaVVdBxxcHczpQEr-lroY35GUyx8olek25KLDAUGdKiFwMM0iYQLq1XynfFhPJ5SMzwkgLz5AkA0jk2hFziOadk7JQ3CswJwsA4eIWtH0EadQbx+TwN9brhsVF9Dp6kJn-V+StECPD8jY4nR4yvCrNjBPiO9AxAbG01k8hg-UauT8jefy7m57G+Z30vJPwxPUhcbQbj5j7PpMoF43IaSWnjM8M5Q2Ryj9+fi3+kBw+F+NJGS6pJhhXY61qaeK475o+jCMVQdfOXcu6Xn-kB20iToq3hXCHjA1GaVpHiB5A6A-RDybWFRtUqAAx-0QVEysShWAhciAMQDR3VQbC3CclSX3xgMPzgITSgCb2nwZ0clGF621TOE3xviwIcw1W3FRX0EIJH2FRbTbTpwQ0oP5FXB0AnU+2u0oXCA6ALSH3Ghv3cQe2DiI3D3N3BQHTpBfifwAg8lkGuhnnaCr2gOo2-Vp0qAPTXQ4AUJvWUO-BhWukon3Bw1NDjFUEiH530KIzozI0QIoIa3VEYhNHmDkhGkRQ6yjEc2mChVeGohclV3BkqGI1IwY3IPpy8I6HdT8NeG5ECLDD6E00pH3DmGcj0Ot2pygAMx8wUMmHVRRktFFh5G7yKxZE8haFPHGFj3OCiO6QQjAFEDqGe08Mdl0F13ZCVUmHNyVSizHT0ErgDW8LZSSyAA */
  id: "calibrateTray",
  initial: "loading",

  context: ({ input }) => ({
    api: input.api,
    trayId: input.trayId,
    saved: false,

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
      id: self.crypto.randomUUID(),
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
          target: "naming",
          actions: assign({
            saved: true,
            tray: ({ context, event }) => event.output ?? context.tray,
          }),
        },
      },
    },

    naming: {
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

        exiting: {
          invoke: {},
        },
      },

      initial: "moving",

      on: {
        test: {
          target: "testing",
          guard: ({ context }) => !!context.saved,
        },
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

      on: {
        back: "naming",
      },

      initial: "idle",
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
        moveNozzleUp: {
          invoke: {
            src: "nozzleMoveTo",
            input: ({ context }) => [context.api, context.testing.nozzleId, 2000],
            onDone: "#calibrateTray.naming",
          },
        },
        modifying: {
          on: {
            back: "moveNozzleUp",

            "set.tray": {
              actions: "setTray",
              target: "moveNozzleDown",
              reenter: true,
            },
          },
        },
      },

      initial: "movingToPickup",
    },
  },
});
