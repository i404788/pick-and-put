import { assign, setup, stateIn } from "xstate";
import type { CaptureArgs, FeederAction, ImageEntry, NozzleAction, PickupParams } from "@/bindings";
import { type Api, unwrap } from "@/lib/api";
import { makeActors } from "@/lib/state-machines/make-actors";

export default setup({
  types: {
    tags: {} as "loading",
    output: {} as PickupParams,
    input: {} as {
      initial?: PickupParams;
      api: Api;
    },
    context: {} as {
      api: Api;
      value: PickupParams;
      captureArgs: CaptureArgs;

      nozzleId?: number;
      feederId?: number;

      initial?: { x: number; y: number; z: number };
      imageRef?: ImageEntry;
    },
  },
  actions: {
    setParams: assign({
      value: ({ context, event }) => ({
        ...context.value!,
        offsetX: event.offsetX ?? context.value?.offsetX,
        offsetY: event.offsetY ?? context.value?.offsetY,
        offsetZ: event.offsetZ ?? context.value?.offsetZ,
      }),
    }),
  },
  actors: makeActors({
    async getInitials(api: Api, feeder: number) {
      const [x, y] = await api.positionOf.query({ Feeder: feeder }).then(unwrap);
      return { x, y, z: 0 };
    },

    async moveCaptureFeeder(api: Api, captA: CaptureArgs, feeder: number, x: number, y: number) {
      const isLeft = feeder < 15 || (feeder > 33 && feeder < 51);
      await api.head.moveToWait
        .mutate({ x, y, align: isLeft ? "CamLeft" : "CamRight" })
        .then(unwrap);

      return api.camera.capture.query(isLeft ? "Left" : "Right", captA).then(unwrap);
    },

    async captureNozzle(api: Api, captA: CaptureArgs, nozzle: number, feeder: number) {
      return api.camera.captureNozzle
        .query(nozzle, feeder > 33 ? "Back" : "Front", captA)
        .then(unwrap);
    },

    async feederAction(api: Api, feederId: number, action: FeederAction) {
      return api.feeder.action.mutate(feederId, action).then(unwrap);
    },

    async nozzleAction(api: Api, nozzleId: number, action: NozzleAction) {
      return api.nozzle.action.mutate(nozzleId, action).then(unwrap);
    },

    async wasteBucket(api: Api, nozzleId: number) {
      return api.placedown.mutate(nozzleId, { to: "Waste" }).then(unwrap);
    },

    async nozzleTo(api: Api, nozzleId: number, pos: number | "up") {
      return api.nozzle.moveTo
        .mutate({ position: pos === "up" ? 2000 : pos, id: nozzleId })
        .then(unwrap);
    },

    async headToFeeder(api: Api, feeder: number, x: number, y: number) {
      await api.head.moveToWait
        .mutate({
          x,
          y,
          align: feeder < 15 || (feeder > 33 && feeder < 51) ? "CamLeft" : "CamRight",
        })
        .then(unwrap);
    },

    async headToNozzle(api: Api, nozzleId: number, x: number, y: number) {
      await api.head.moveToWait.mutate({ align: { Nozzle: nozzleId }, x, y }).then(unwrap);
    },
  }),
}).createMachine({
  /** @xstate-layout N4IgpgJg5mDOIC5QDEyTAJwAoEMM4FtYA6WMAFwFcAHAYjPIG0AGAXUVGoHtYBLc3lwB2HEAA9EARkkA2ACzEA7AGY5ygBzLJAVjkBORZIA0IAJ5SATJOIzmy5duaTm65jMcyAvp5Op02PEISAi4AN14hKD8ITFoIYTBiCNCuAGtE6MxcfCJiEPDIzIwEZK4AYxwBYRZWGtFuPiqRJHFEPVliC1U5Zj1tdR6LPpNzBAttbWIDLW0dRT0LCxlVb180GICcki4AMx2GAA0ATWIK6ioMCKj12PihRNL04iLsoOJd-Ypj05xzykvCjdiqUKk0anUWg1+IJmqAJGNFOopm4LHJ1Oo9OpbGoRogrG5iFo+m5nJp9MpViAXoFch9DiczhcrkVaJgMFwMMRqAAbSo7DkEZ5A160vb0n5-AHXfwlIQpUEw8Fseo8aHCUTwxGTQzqRS2bQyWQyGQWXFjCyGYiSZTjZQLbSKeZySnUrbvMVfE6hHDc3gQSpgADyHvI9Ao7s+5GOEM4qqaGrxiORJrRGKxzBxZjxkj0ek6iiW1p6ijkMj0LuFNO2Ie+3t9-vIQZDtBwEAgEfpMZAUPjLXhFqRehRqcx2OUZsWfU64zLWLk2j0ckUFf8IurkdrPr9AeDkdo9zETGVkLjMITCEki2sJtmdkdzC6egns2sC3Rsxk6kWA2dPiplbdOlPWIOtt0bXcGFoRl-jALsezPPtE0HYd0VHDNxyzMY7WsSREURDQf3GFcNjXDtgOgqVkBwXhuUgWgMAoDBTDg091UQhAFmsKxdXUZxZAdZhtAnRZmBsG0emUY0LGYFQvD-V03nyK4ADkuAALzU2i4gSJI5TSDIAMUsIVPUzSwFleVKkVNgWMaBC4UQE0zX6PNpn4+deMXOS1lXKsyPIAAtYghFM2jiBoWgAHccFgRtbLVWFWgQBwkR0FNP1zOR9GMTDrSxYhUKHLQljka0LGIrI-KAwLgtCxIIoo2Dj1jOy2Ic5L+itA1UQyxdsrNHMOiJXQi0UXp7AqzY3mqoKQo0sKIrmsziHILgoCgWj4t7dqUq69KMT69oBpNPNeiGNRZAMI1JtImbavm+q6FgHBQia9gT1axL4UvQ1CTUVwC0UfoxtNXKlhkK07XtQSdCy5d5MM0VI1muriHiSKhH3VHVvWzbmu7VivsQOQugKtRHUnBwFkUAaHSRBchl1Jxc0RcsEd8wCQxRh60a4DGw3IfyAq2+yktsPNHERS7lERJchNyyWxMxXjpMvL8bqqrn7uW9HMei2K3pVT7z0daxuu0CxXD0ZYstpqdVEZssXCB1ENc55HtbC3WoN+C5DY+hKTctc3Ld6G25GO+cyfO5RBIGIdyvZkjNY9pawv1gRIm0+5dJSJ4FKRhhueWjOrgs8orOqGz8fgtqkp+6xVA0GSLWBh9ad4pQF3kJYDXE9Q3emrW08SCiTIe7OHj0-PEfXIvPdH33-nHszy4VKvahrwmg7Nm9Q+t7oBqB5QrVkUqrG-EnJEHwuKCCnYgVObkeDoh--BWtaNv9lrA-Yh3CSHIaF27QrA5VGNIDorh3BdFmBoSQA8k6VXdvPN+Gx3jUDAJjVBmAP642-gTY2f8SYAJJMAy80gBpuAhrHdwMhZI9FcL+HyydkF31IJQMoqQrhJAgFpWAHCuGRFwV-EWdd4T-2trqJcJoobuDNBiRQSguhWD1AuSQ+hE7MKQUPD2-DOHcL0akegAjuE4xEVvQh7UGE2HNnHFQnF5ajAGIoxYNpDSOEXNIbQN8SDPQKFASeud9JCg5m8PxZcQSVyEIwZQm93o-22vXY0XE7BLDSdIT8NMwZ0KVu0QYl4uhyT-CFGI8AWgFzKQk0W8IAC0uEzSqCtHYSSGYsqOC-IJHxpAKA0CNr-Kxij5BuDRH1UqZ9hIWGIBMeQrhpKuA0P0LpSlAT+D6Yk+EZYIaXkcCTbK+gLYTi0MQJcMxXGqDLOorp1VjhrOqYgO0E4nBIk8voEskjipXJrAyJelEgS3LEYgC2J95iflcBmHiBZhLSGIBmIcaITS2ENEw-8oTb5Ri9FuBsTZIz-KJggXUE5rR5gvmNDQ4xLZ6ApIgqaaLvhj0KNRWiEBcXnj4sS2hjo9RdAGGAvEk5Og6F1AsW0aJvHUtIssqAqkHosvYuoxwnRujkpLPAihCsFxd2tnqPoxoMSaJRSwnRRdZU7V5QgOhkzXGTnUC5QS3kDXaLRcXWiJqkrzAGkMPMGhMqfjJVIz5qdUa9IDusywWTwFYkbhMLoJMQUGDFVomlc82Ej15hjV18J+iTB6CmIGksVBmtkC4KZCxrbyDtHqAN89U2l0iBmtoBYYWYgMLqewILw1SAmC47uNpeizEpciipQsF4SiZJEaVZl60cTGscmWFtBIlicNaI+sw-pDGSW4Fw0gq1sOwRgKd7rMItoKsMx0DoSZUsTbdLWe6n4v2ZSGu5F4LSUMdAVNMszLZX0HbPYdt6uAYMSrXPFBokTcTzY4XQuZQbgJcKJb1NrUkyQdPDK9Kd56GKuAep8mEgZ5gLDaC2CiMSSR3TVTDQi-QusfQC59Hb8WdSgaWa2LGhjX3FehthFGoDsM4VOh0xLJGYggdIdE8jfo0OY5s0t7G0NunCXWmjeL5WiRjSTC2KreKFukgoIlnEZJeVLF0vxkAp3wKjs4PoGJmB2AzDByw7hCQHXQilHQ3hvBAA */
  id: "FeederParams",
  initial: "setup",
  context: ({ input }) => ({
    api: input.api,

    value: input.initial ?? {
      id: self.crypto.randomUUID(),
    },

    captureArgs: {
      side: "Left",
      brightness_prec: 0.5,
      flash_inner: true,
      flash_middle: true,
      flash_outer: true,
    },
  }),
  states: {
    setup: {
      on: {
        set: {
          target: "setup",
          actions: assign({
            feederId: ({ context, event }) => event.feederId ?? context.feederId,
            nozzleId: ({ context, event }) => event.nozzleId ?? context.nozzleId,
          }),
        },
      },
    },

    movingFeeder: {
      invoke: {
        src: "headToFeeder",

        input: ({ context }) => [
          context.api,
          context.feederId!,
          context.initial!.x + (context.value?.offsetX ?? 0),
          context.initial!.y + (context.value?.offsetY ?? 0),
        ],

        onDone: "offsetXY",
      },
    },

    offsetXY: {
      states: {
        capturingFeeder: {
          invoke: {
            src: "moveCaptureFeeder",
            input: ({ context }) => [
              context.api,
              context.captureArgs,
              context.feederId!,
              context.initial!.x + (context.value?.offsetX ?? 0),
              context.initial!.y + (context.value?.offsetY ?? 0),
            ],
            onDone: {
              target: "validateOffset",
              actions: assign({
                imageRef: ({ event }) => event.output,
              }),
            },
            onError: "capturingFailed",
          },
        },

        validateOffset: {
          on: {
            "set.offsetXY": {
              reenter: true,
              target: "capturingFeeder",
              actions: [{ type: "setParams" }],
            },

            "add.offsetXY": {
              target: "capturingFeeder",
              actions: assign({
                value: ({ context, event }) => ({
                  ...context.value!,
                  offsetX: context.value!.offsetX + (event.offsetX ?? 0),
                  offsetY: context.value!.offsetY + (event.offsetY ?? 0),
                }),
              }),
            },

            next: {
              target: "#FeederParams.movingNozzle",
              reenter: true,
            },

            capture: "capturingFeeder",
          },
        },

        capturingFailed: {
          on: {
            retry: "capturingFeeder",
          },
        },
      },

      initial: "capturingFeeder",
    },

    movingNozzle: {
      invoke: {
        src: "headToNozzle",
        input: ({ context }) => [
          context.api,
          context.nozzleId!,
          context.initial!.x + (context.value?.offsetX ?? 0),
          context.initial!.y + (context.value?.offsetY ?? 0),
        ],

        onDone: "offsetZ",
      },
    },

    offsetZ: {
      states: {
        nozzle: {
          initial: "up",
          states: {
            up: {
              on: {
                waste: {
                  target: "wasting",
                  guard: stateIn("offsetZ.sucking.suck") as any,
                },

                capture: {
                  target: "capturingNozzle",
                  guard: stateIn("offsetZ.sucking.suck") as any,
                },

                "nozzle.toggle": {
                  target: "down",
                  guard: stateIn("offsetZ.feeder.open") as any,
                },

                save: {
                  target: "#FeederParams.saving",
                  reenter: true,
                },
              },
              invoke: {
                src: "nozzleTo",
                input: ({ context }) => [context.api, context.nozzleId!, "up"],
              },
            },

            down: {
              on: {
                "nozzle.toggle": "up",
                "set.offsetZ": {
                  reenter: true,
                  target: "down",
                  actions: [{ type: "setParams" }],
                },
                waste: {
                  target: "wasting",
                  guard: stateIn("offsetZ.sucking.suck") as any,
                },
                capture: {
                  target: "capturingNozzle",
                  guard: stateIn("offsetZ.sucking.suck") as any,
                },
              },

              invoke: {
                src: "nozzleTo",

                input: ({ context }) => [
                  context.api,
                  context.nozzleId!,
                  context.initial!.z + (context.value?.offsetZ ?? 0),
                ],
              },
            },

            wasting: {
              invoke: {
                src: "wasteBucket",
                input: ({ context }) => [context.api, context.nozzleId!],
                onDone: "#FeederParams.movingNozzle",
              },
            },

            capturingNozzle: {
              invoke: {
                src: "captureNozzle",
                input: ({ context }) => [
                  context.api,
                  context.captureArgs,
                  context.nozzleId!,
                  context.feederId!,
                ],
                onDone: {
                  target: "up",
                  actions: assign({
                    imageRef: ({ event }) => event.output,
                  }),
                },
              },
            },
          },
        },

        feeder: {
          states: {
            closed: {
              invoke: {
                src: "feederAction",
                input: ({ context }) => [context.api, context.feederId!, "Close"],
              },

              on: {
                "feeder.toggle": "open",
              },
            },

            open: {
              invoke: {
                src: "feederAction",
                input: ({ context }) => [context.api, context.feederId!, "Open"],
              },

              on: {
                "feeder.toggle": {
                  target: "closed",
                  guard: stateIn("offsetZ.nozzle.up") as any,
                },
              },
            },
          },

          initial: "closed",
        },

        sucking: {
          states: {
            idle: {
              invoke: {
                src: "nozzleAction",
                input: ({ context }) => [context.api, context.nozzleId!, "SuckStop"],
              },
              on: {
                "sucking.toggle": {
                  target: "suck",
                  guard: stateIn("offsetZ.nozzle.down") as any,
                },
              },
            },
            suck: {
              invoke: {
                src: "nozzleAction",
                input: ({ context }) => [context.api, context.nozzleId!, "SuckStart"],
              },
              on: {
                "sucking.toggle": "idle",
              },
            },
          },

          initial: "idle",
        },
      },

      type: "parallel",
    },

    saving: {
      invoke: [
        {
          src: "feederAction",
          input: ({ context }) => [context.api, context.feederId!, "Close"],
        },
        {
          src: "nozzleAction",
          input: ({ context }) => [context.api, context.nozzleId!, "SuckStop"],
        },
        {
          src: "nozzleTo",
          input: ({ context }) => [context.api, context.nozzleId!, "up"],
        },
        {
          src: "saveParams",
          input: ({ context }) => [context.api, context.value!],
          onDone: "saved",
        },
      ],
    },

    saved: {
      type: "final",
    },
  },
});
