import { assign, setup } from "xstate";
import type { CaptureArgs, ImageRef, PnpError, Tray } from "@/bindings";
import { type Api, unwrap } from "@/lib/api";
import { assignPartial } from "@/lib/partial-assign";
import { makeActors } from "@/lib/state-machines/make-actors";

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
      count: number;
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
    setCount: assign({
      count: ({ event }) => event.count,
    }),
  },

  actors: makeActors({
    async save(api: Api, tray: Tray) {
      return api.db_tray_put.mutate(tray).then(unwrap);
    },
    async load(api: Api, trayId?: string) {
      return trayId ? api.db_tray_get.query(trayId).then(unwrap) : null;
    },
    async headToAndCapture(api: Api, x: number, y: number, cArgs: CaptureArgs) {
      await api.head_move_to_wait.mutate({ align: "CamLeft", x, y }).then(unwrap);
      return api.camera_capture.query("Left", cArgs).then(unwrap);
    },
    async captureLeftCam(api: Api, cArgs: CaptureArgs) {
      return api.camera_capture.query("Left", cArgs).then(unwrap);
    },
    async captureNozzle(api: Api, nozzle: number, cArgs: CaptureArgs) {
      return api.camera_capture_nozzle.query(nozzle, "Back", cArgs).then(unwrap);
    },
    async pickUp(
      api: Api,
      fromNr: number,
      nozzleId: number,
      tray_id: string,
      start_x: number,
      start_y: number,
    ) {
      return api.pickup.mutate(nozzleId, { Tray: { tray_id, start_x, start_y } });
    },
  }),
}).createMachine({
  /** @xstate-layout N4IgpgJg5mDOIC5QGMCGAbAlgIwE6oBcwAVfATwGJkBBXKWAbQAYBdRUABwHtZMDMuAO3YgAHogCMAVgAsATgB0AZiYyAbDIDsADjlSmctXIA0IMpIBMWhU22apuzZqYWHUgL7vTaLHkIlyClhUADcwZjYkEG5efiERcQQpTVNzBAlVBX0mJjVdC20pOSUdT28MHHwiUlQyBXQuVAhMQSgKCCEwBRaQrgBrLp9K-xq6hqaWqAQerjQ4wQiIkRi+AWEoxIsJGQU5XJUlLWcNGSlUyTsbHNyJOzknCzKQIb9q8gVBVABbSaCwAiWURW8wSFyKCm0MhKUjUmhkWjkWnOCFc2gUalykO2Mm02gsmhKTxeVQCtQ+31+xP8gM4PFW8Q2iFhyKU+l2mjUalusgK8lORIqr1JdU+P1aFCIsABrGWdJBjPS2iUijhcjk+L0aisrORWiUCgsFk5FiUhqUGgFvhJowUwRCvw6gi6MwGCipbzJdsm00EvTma0WMqBcrWoIQJUUyW0tyM0Oj2mRSoNBPUTjhpykHi8z0F1ve7t+2FQyD6NOiIYZoESEi5mghRSUdjUDi26uRGTU+oc9i5eUz0iz5StI3zucIv0l0sitNioYVNaYdcKxSbLYkbbMkhrO27DlUtlh9ktww9dQLrQUXy4zQAZmRflewmXgXOq4h5F2tVDM1JpHoE5u6Q5BYBoGDIEgWIiyoOMeQo2ueUCXtemB3r8sD-AAwlwACughTrKs6VmITJMFINiFNoi6GC4ewmIBuhonsnbXBYTC3AYsF5mSCFIbe97iuh+HBoR6xvggXJMAoNbKp2UhGtsKT0S4uxSEotyUaaMLrpxI7cWO-AXlefG-Lg-y4GQz4VqJxEIPIaKLpREjSCaclFGoiYOAoPauHCrLgRa2busKbr6ZMvEofxbSmQQqADAAol8HAEBZQYzvS1mJASS4QeaSiHHicLuYBGT2ORGKkfCjY4oOObDqeIV1WFRkRSZ-yxWAABi2HoOglkiWGWUQjlnb5fi6jIvcigSKaBXFHlmk6fVPGPmA1CCBAGGoEl2Gme0nTdL6-SDPpwXLVwYRrRtW0EDtYA+n645CIG07lv1CrmnWUa2HYEENhYE0GAaMJGrChhqkegUnfBoWGedq3rZt227WAuC4FwuAKBw6CEDe6NfA1J6nTDiErZdiM3aZ92zI9CysH16Vhh9WQ6N9mi-cU-2AZykn3Jy2x6Hs0ZqItRONRe0XtXtToHb0rpBdDYuIRLAxU-6T106lr0Mwqg3RiaI04mNRVpLiahSZo9x6gYRpyCLCsnmFytgBQKNoxjWM43jBNwaOisKE7qs089BHa2JTmXJC5qQriqkYopaQZJmBpOS4Rh7FChp277DsXmgSOTB1qCYOgkB-AQWG4UJaXymHMhWF5hiFBkiJsXRJuUei0YHJmBistoWd6X7ecUwXRclxAZf0zXNnbJBEKquB01GDoEjIjoOyaAU67SCNNaaAPZ7EyF+etIXxel9F5lT6+M+QXWpwqCm0ZMI2yKyJJhp8y4OiQU5B8KJOMKHBMAlkgAAVQ4FQa6t1r5EU2AUfUEg2Z63sCuTmaQih1nVPcOEpFppyAgv-QBudoG4EmAAOS4AALyoSXKWzpDpyyhu8YhiFh47QodQ2hd0Zhq1piwWBGVEBmjRNuFwhwWZGF1JvXY3NN7IJUK4GQRC4AGTYaQzhNC6Gu3RpjbGBBca4HxvLFhqiwrsLIa0ShWieGHT4cHYSocbL4gKKBFQeQnCsjZm-C2biTSQlYvzW2kM6rBVYcfEep8x4XzMilF6L44HCPsCBF+nYjBKkOHoGQ0jFAyDYrcW4OJgJWBUVKIBICBgQAgRQAA7qgKU4RNYJKESiQ0dYSicn0LoHKeg17SGUIaS2rc8T9xCYTG04TgGgKqZAj2yAwAABEuA1P4SHaemxFySW2PsXEUI7CyDfv0i2Dh+blXUMosZPsyThMwBAOhUy+gQMEWGdcpw3EuF2eoU0xsmRyQhOcuOBhYxZmzIIa8cARAmNqGsm+iQfkIAALRkTVGqAq+JppKjhP-cYzRWgwsSUkeOYIDQg3wVsfy-9RSTHxS0pBRp0S9yNMqKwUIWTgkzGqVSUITidguUOcZ7wAAWmApQ0rDL+OsWpfwvwKC-VQ6DJAvy8tkE0BhdD3BrP-L0eLHHrOEeuLI1wuS-lkEUOSiYJCGpyOuIWBg9CPEuVxQ+isxUKgOYBU4IFN7NgIWqxsuQapQudTnEmyFUI6urrCkiZsILyA+YaXE9wJpqnrIiCCOQnCov-mdC6CNSFgFdWHFwiZWTKq1ASSEJyCHZqPk7QtNlNRDX8XkHeRhsnFVIvqKE9gLYysXFqGtQ8NFRPPhAet1Y8lkXkGqDQLM8k1nbIuHc+zeyFBNYG5h1yzERq1nqxU9x3kFEhF8o0LISjKCcocF+TgMlKFKWo7odyC26qjekQwlrWKQVxC-TMeJ20YL2Moc5bMCHqjrqM-lVy6iTIqeAjg479XJAvb+WM2w+7InKgoOuchKLyVcIYB1kGnUAO3eok+UBrHcIQyiPUUlGyslcLGpEgFkhm2wRpTFWwOKOt0tB0jESOEjvHtRyCpblwIO2MkSTGGlXYacJO-BEh71hTqWUndzSwxWGcFJWEwM8pckRGvNihqW2yRUInZTF45mTCWSs6j64nBYeSDOj6BDXC6nrtGaaRpeTKm0MLHj9UYMlkmBAkTqh9RqVUGzH1bE8oYbxAadUbMHD3BhL+TwnggA */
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

    count: 0,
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
        set: { actions: "setTray" },

        calibrate: {
          target: "calibrating",
          guard: ({ context }) => context.tray.slotCountX > 0 && context.tray.slotCountY > 0,
        },

        test: {
          target: "testing",
          guard: ({ context }) => !!context.saved,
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

    calibrating: {
      states: {
        modifying: {
          on: {
            move: "moveAndCapture",
            setCount: { actions: "setCount" },
            set: { actions: "setTray" },
            retry: "moveAndCapture",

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

        moveAndCapture: {
          invoke: {
            src: "headToAndCapture",
            input: ({ context }) => {
              const count = context.count; // Adjust for zero-based index
              const { slotCountY, slotDeltaX, slotDeltaY, lastUsedX, lastUsedY } = context.tray;

              const slotY = count % slotCountY;
              const slotX = (count - slotY) / slotCountY;

              const x = lastUsedX + slotX * slotDeltaX;
              const y = lastUsedY + slotY * slotDeltaY;

              // debugger;
              return [context.api, x, y, context.cArgs] as const;
            },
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
            setCount: { actions: "setCount" },
            set: { actions: "setTray" },
            retry: "moveAndCapture",
          },
        },
      },

      initial: "moveAndCapture",

      on: {
        back: "naming",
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
            capture: "capturingNozzle",
            waste: "wasting",
            placeDown: "placingDown",
          },
        },

        capturingNozzle: {
          invoke: {
            src: "captureLeftCam",
            input: ({ context }) => {
              return [context.api, context.cArgs] as const;
            },
            onDone: {
              target: "pickedUp",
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
            retry: "capturingNozzle",
          },
        },

        wasting: {},

        placingDown: {},

        pickingUp: {},
      },

      initial: "idle",
    },
  },
});
