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

    async placeDown(api: Api, nozzleId: number, x, y) {
      return api.placedown.mutate(nozzleId, { Place: { x, y, z: null } });
    },

    async wasteNozzle(api: Api, nozzleId: number) {
      return api.placedown.mutate(nozzleId, "Waste").then(unwrap);
    },
    async dropNozzle(api: Api, nozzleId: number) {
      return api.nozzle_action.mutate(nozzleId, "Blow").then(unwrap);
    },
  }),
}).createMachine({
  /** @xstate-layout N4IgpgJg5mDOIC5QGMCGAbAlgIwE6oBcwAVfATwGJkBBXKWAbQAYBdRUABwHtZMDMuAO3YgAHogBMTABzSAdNIDsAVgAsyjQGZpTAIxMAbABoQZRAFpdu+bokGdATmVLlDiQ80BfTybRY8hCTkFLCoAG5gzGxIINy8-EIi4ggGiiZmCO4GcqqGmsr5ig4GTIqqit6+GDj4RKSolLBgBHJEsPyCUFEicXwCwjHJ1soSOaW6BpoSKpqquqrpFraKcsq6buW5UpoblSB+NYH1jc2t5N0xvQkDoEMOipo5syPLmkwSsosIugWPk6rSNTKSYlVSqPYHAJ1chydBcVAQTCdCgQIRgORIsJcADW6MhtSCDVh8MRnQQmK4aGuUQunB4fUSg0kElUcgchgkO0U0icsk0aVMiF0mn0qw+zmcTik0gkEOqUMJZDkglQAFskVAqPKCbTYvTrkkhc55IoDK5dGVlIomCMFoKEDpHjJSmDnIZpCK5f4CcdlWqNRQ2gRdVd+obvjy-kxiooJEDSgZjPb9NJWdbiu9DAmvYdoUTQmEA6jBOiKbi5PijjCCxryYIsVT+jTWD19WGmd8ZgowVIHKoHB4WZovtNlHILfdAWVtPzwT59tqq0TKx1NdhUMhsSG24zbkbZHJTebLdbbV99Py5O53KppQOHDmFb6VwGg9v4u2999jYezQ4Leop4sl8wLyNI9hqNaijCqaXjziuioVouq5yKqXCIgAZmQAZoRE74MjcYiSB6cj2Ka8yKCo9hzMoXwPI8+R9iUTBTAY7JwVU3pLkqL6dKh6GYFhAa4M0uBkPhBodh8fxKAYFFUamPwgTypHRqokwehaTDvI+PowrxUD8Zh2HIk0LRBhqEmfkRCCWOsCixrOtj-r8AoZG4TAOc40HLLYEy6dxSFcShaHGQGZlnA0Vm7jZli3qsBjqOpEzSPMHjnmpcjaUw5RyalIqlAFeY8chGpGYJJmaiJBCoLiACiqocAQ4ktpcO6Eck0mkbJ8mgTR54WqMOhSK4OjrGsc6cbmiEGeVQnItVtVgAAYgArug6DRR1xEyeR5QKf1yYJt2PKpu8EjzHMRUzaVfGhRVr5wAQABaW3hl1ZFyftfVKfaHgMU4HhffkF3SNdz63YZuFFmiGL1jieLITdwVldDZIUo2QjNtEdIfjFySOYe6xWDI5Rxq4dGzAorjqQOZplP24P6ZDSFNatuAwyWcNYuWCEQyjfFoGzHPo-DmOCNjrZ49tCCE9B-4pmTGgOF8t7ZLkkxTBapr3E4TPLizQsEOzAZgLguBcLgcgcOghAYZbqpBdN-O5mVRsm6LDaEE2rBvR2VjcoeygsVI7yUQY7h0VIbIDhoHpWjaF36yVAuGYtuIorDZaI8FyOu3x6dgHWXvUr7rW4wR70kZ9vXUb97kkTyrgfIr6nJ07UJlYXFBmxbVs23bDsd3pBup3IhfF5S3tY2XON6tL4Zy8TiuxsrGU6CdbgSJyQ4su3s3uyLUDLagmDoJAITNH7X7zKK3I-AO1gt9MXyJQ446cpmHm5IV8FIy7ndBaoGFhqE+Z8L7VTEtfGytgDyMVPMKB+w57SpE8v2JwiYdgXWmA+P+ucAG1DKhZToz0QgEC4BwaBBNOREwVqTVeFM-ojAULYYEiUpyxjBng52zMx7EKgKQiKBBzjl3npXDsagwIzDNPoSCIwvipTHICPsIwLpfTjO3fhFB1ybioUKSMqkYxxnUAmJMGQLysl7HJbSvJ8hcKmk+GE-CMQQHPhQDgmBNwAFVKGiNDPjYiwJxyyWcDscC0EBosjZOUcJOxSazE0U9MqHjNyQB8RQAA7qgdokQ-HtXetveQJR7jqXUCKbeZihSfxyDEjBagpCJkSe0ZJnjcQQHSQPZAYAAAiXAMkSzyQvKShTDFlESgUWwdhImsj7NyVIcTUwJO4Y4okziUltPSRAC2vi57+JltvD4ozSkTIqRleyYJuQ7GWACFiTSUKHw1AAOS4AALxeW44spZ4a83-k4pJQCQGdGeW88+k9xaSzakMr8IowSGOBFkTQMiFFqByNBAqUoLwcQXPgv5zSAXGyPsC95YAe7m0ttbW2BB7a4EdnzXF9zgEEqea84lYLp4DJYHohAiKcrjljPMDQOU2HIPMTIJ06xVA7DNLIG0k1sU8NWf8wyDzOhgPPhACgkCWq7PyR2RFA4rzBxkBoOM2966ICUDYSc3IbVKHyHcsqWS8Wak+dzBGw9ArOKdauNlpdOWDPEV+OMJF+QjGjHMgC0hzycl0NEooNpvJ2FsA6vinSNS9P6ZnLm2cPXFVaEqilG5019MEL6n2-qdVQpssGhiKhewRrKFG5Mth1YxMolMbQDh7HypWUqNZrSNSbKzt8nOCq+0FvWYOjgZaZ4VqloGmyMLWTFPhcURFaxImtptQ8Tkp0U2GS2RQjxyJXU5rpYq51chD0cGPVAGdHKuU1rkKG+t4FI0ZWjrM8CbF-wVLnPOQQ6E4AiHPRkCukkvzmF3QlJKcl7BpRFUKWN-5iiuHuFg487c4QIg1POiDNlUjnjeCaDQwo44WklO3FU6pOh4eskMbknkPCUTRYxJKGVchXjcH2O8A524AAtMDtDowEiM-4FAKycIYEo9gRxOFIsCfIywm7-gMO3GstHIULqGAUTyrg2LgWKPeTkXwDVzFQzoWMbFpjdtA7m3DWn8PJEsOyGDag4OpX7Ih7l2g2R5FmKUSMVh94s3uvNKAImZb6AkANDeswSZk2MY05ZI8U75yhlwQsmnwP0cQEa1YOxtDlD0GMuioo2OjVvhHOVdmD6Mo9hFxzuWEA8aJjydkuVJwq3tNaBiakShWilZKkLY9C6RfDP2UYZF75ZDJjaDKRQsoqBGFaEmVoKgpcCnVwFx9T7qvG-7bQ6tpNaUouaSpstg5LeKagzMMoRvpfzc656B2vz9iUQ07S6kNCTDjKZiYLC4wDmgkoH4tnfkXtXK96tIcg45SzDc-kTaMimmyPcYUXI0VxjU5tvNzjMCuLANDzqlFRjWEotcvQFoLtWDjDUuZDx2SLJqxD8dl71lpI4MTyQzo4caxyo6ZHFrwJXjbZMdtwcNsONS09hlO2iXn25z5gohieyuE0LOBR9hSICslUZ1IGh92syZaqvbkAlf8nuFx6CuRVN1ou7IbI99rBkTBNoKXPaZdeuyVDpronOSxgKz8SVw1OSEeTFIFYFzlFWlvE4ZQRu02dAzYRPZ71Q1in5PMCO8zuvmP0MhmJqRBoikN7jxC-bNxTqV+4a0WVislex3oAaeg42aXRR2o317b019nM+gXVpmNTDz4gOm9OlD7RYvkHH3ggA */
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

            testZ: "testingZ",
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

        testingZ: {
          invoke: [
            {
              src: "headMoveTo",
              input: ({ context }) => [
                context.api,
                context.testing.nozzleId,
                context.tray.offsetZ ?? 0,
                { Nozzle: context.testing.nozzleId },
              ],
            },
            {
              src: "nozzleMoveTo",
              input: ({ context }) => [
                context.api,
                context.testing.nozzleId,
                context.tray.offsetZ ?? 0,
              ],
            },
          ],

          on: {
            stop: "capturing",
            "set.tray": {
              reenter: true,
              target: "testingZ",
              actions: assign({
                tray: ({ context, event }) => assignPartial(context.tray, event.tray),
              }),
            },
          },
        },
      },

      initial: "moving",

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
              return [context.api, context.testing.nozzleId, x, y] as const;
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
  },
});
