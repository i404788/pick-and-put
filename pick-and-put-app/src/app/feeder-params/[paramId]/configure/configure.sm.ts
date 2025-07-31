import { assign, fromPromise, type PromiseActorLogic, setup, stateIn } from "xstate";
import type { CaptureArgs, FeederAction, FeederParams, ImageRef, NozzleAction } from "@/bindings";
import { type Api, unwrap } from "@/lib/api";

type ConvertActions<T> = {
  [K in keyof T]: T[K] extends (...args: infer A) => Promise<infer R>
    ? PromiseActorLogic<R, A>
    : never;
};

function actors<const T extends Record<string, (...args: any[]) => Promise<any>>>(actions: T) {
  return Object.fromEntries(
    Object.entries(actions).map(([key, fn]) => [
      key,
      fromPromise(async ({ input }) => fn(...input)),
    ]),
  ) as ConvertActions<T>;
}

export default setup({
  types: {
    tags: {} as "loading",
    output: {} as never,
    input: {} as {
      paramId: string;
      api: Api;
    },
    context: {} as {
      api: Api;
      paramId: string;
      captureArgs: CaptureArgs;
      testAndReturn: boolean;

      params?: FeederParams;
      nozzleId?: number;
      feederId?: number;
      initial?: { x: number; y: number; z: number };
      imageRef?: ImageRef;
    },
  },
  actions: {
    setParams: assign({
      params: ({ context, event }) => ({
        ...context.params!,
        offsetX: event.offsetX ?? context.params?.offsetX,
        offsetY: event.offsetY ?? context.params?.offsetY,
        offsetZ: event.offsetZ ?? context.params?.offsetZ,
      }),
    }),
  },
  actors: actors({
    async saveParams(api: Api, params: FeederParams) {
      return api.db_feeder_params_put.mutate(params).then(unwrap);
    },

    async getParams(api: Api, paramId: string) {
      return api.db_feeder_params_get.query(paramId).then(unwrap);
    },

    async getInitials(api: Api, feeder: number) {
      const [x, y] = await api.position_of.query({ Feeder: feeder }).then(unwrap);
      return { x, y, z: 0 };
    },

    async moveCaptureFeeder(api: Api, captA: CaptureArgs, feeder: number, x: number, y: number) {
      const isLeft = feeder < 15 || (feeder > 33 && feeder < 51);
      await api.head_move_to_wait
        .mutate({ x, y, align: isLeft ? "CamLeft" : "CamRight" })
        .then(unwrap);

      return api.camera_capture.query({ ...captA, side: isLeft ? "Left" : "Right" }).then(unwrap);
    },

    async captureNozzle(api: Api, captA: CaptureArgs, nozzle: number, feeder: number) {
      return api.camera_capture_nozzle
        .query(nozzle, { ...captA, side: feeder > 33 ? "Back" : "Front" })
        .then(unwrap);
    },

    async feederAction(api: Api, feederId: number, action: FeederAction) {
      return api.feeder_action.mutate(feederId, action).then(unwrap);
    },

    async nozzleAction(api: Api, nozzleId: number, action: NozzleAction) {
      return api.nozzle_action.mutate(nozzleId, action).then(unwrap);
    },

    async wasteBucket(api: Api, nozzleId: number) {
      return api.placedown.mutate(nozzleId, "Waste").then(unwrap);
    },

    async nozzleTo(api: Api, nozzleId: number, pos: number | "up") {
      return api.nozzle_move_to
        .mutate({ position: pos === "up" ? 2000 : pos, id: nozzleId })
        .then(unwrap);
    },

    async headToFeeder(api, feeder: number, x: number, y: number) {
      await api.head_move_to_wait
        .mutate({
          x,
          y,
          align: feeder < 15 || (feeder > 33 && feeder < 51) ? "CamLeft" : "CamRight",
        })
        .then(unwrap);
    },

    async headToNozzle(api: Api, nozzleId: number, x: number, y: number) {
      await api.head_move_to_wait.mutate({ align: { Nozzle: nozzleId }, x, y }).then(unwrap);
    },
  }),
}).createMachine({
  /** @xstate-layout N4IgpgJg5mDOIC5QDEyTAJwAoEMM4FtYA6WMAFwFcAHAYgDswAPcgbQAYBdRUage1gBLcoL70eIJogCMAFgAcxAGzsAnAGYlS+bIBMsgOwKlAGhABPRLuvF2AViWy77Jc-Z7VSgL5ezqdNh4hCRkVHShHNxIIPxCImISUghydrrEdhpK6ur28vLqhmaWybrSyuzZFezSBvqq0nY+fmgQmLj4RMQANnw4EIL0ULQQYmDEAwBufADWY-6tgR0kPX0DUAiTfADGOPH0kZESscKi4tFJNfJp7PJ2+eq66rV2RYjyZXbSqt85qQZqjiaIHmbSCnRW-UGw1G43oU1mxBBi2C3V6kPWmx2e1Ysk4h2ixz2iUQqXYxF0710zgMt1culMFis2XJslcnz06nkWRuQKR7RRBD4EzWSOhjFh8LmLVBS2IguFgyRGzh212pwOXCOAhOCXOiHqSnJBXUXx08n+ql0rwQVLsxFUBhNNScjwUjt50uRnT4ADMfaEABoATWIO2oVAwazFY02CL5YJIvv9FGDoZw4cokcGyqmWPVXHxvG1RL1Npp9pcVOqejsBi0L0ZyXNZOcWQMqjy31k0l0HoC-O9fsDIbDEajmAwfAwxGoXV2PqnBERnoHiaHKZH6bH2cxarEGqiRbip2JCBpdoM0jy7F0loqsg71t0FTtJst7x07BpBj7C1XxCTYdiAmHAukECBdjAAB5ddyFoUIANg4NCxiYsT1LXRy1UStnDkKk61ca0viyYgnFUB97AyVQ7EaXxgRXBNEOTchUxAsCIPIaDYNoPoICY4cUMJdDQCSTDFGwpQqzw2t6yfexVFIntJNcGkXHNX8ZRRQCN2A0DwMgmDmIYZg2E1Ak0N1ESZGsMpJOcUp5E8aRqnUJ9MMNaQGlZT99BqH86PjWVtJYkM2P0zjDNCWhR0zMBBIss4rLLcScOrfDZMbUoaOITQ7HUbDLUcdyNK9NdmNTGKsygZAcEELpIFoDAKAwcx4uPSzJH1UpySvWpZHy1xqIbYpTVkYh3nIjsaNpGoSv-eU1gAOT4AAvFb6ujCUZilftGIWwZlrW+qc1VbECzMo8dUSzqEEkojtDSAwHFZORPNkB9ZDmxjgoALXgnAJjii7UPa66LjsB9yRvb5vhctR5CIx5xMeaQ3xcL9vAChigtgn7iHoVb1rGGhaAAdxwWBOLaq7T0dAx7Sefr7Dkf4DERox0hcNxvIcTHml2nHmLxgmjuJugRaJ4hyD4KAoHq6mSySumGaMX4Wa-a1vkUGjHAMIwrmcDQvsF0JhcJ+riBGUn6AYc2xml2X5eBoSOqSeQKmUOoby5TDnOG-UFFsZ6vMMTx3SxgWtNx-G7ctvhrfgih+IoH6FeEm6YfJTt3dcG5UlkIj2C-caKgeAptHIipjajoWY9FuOE-JymgcPEGadLTylDKY1HCUf5OTbIjUbKJ7HHNJQpvL6vB1riWLabkQoRGcVYx2v9vujuexgXtYTrzfdztbl2wZkCGFOfW8Ybhx9Gx7RzSJRjRK67vXp7K0268lyqlrtzbV+XSOM8P5bzTBmKqh0iZ7z3PsQ+WpQangKPTCSNR6hDVVprDmVwuyOlrP1Aob9k7kDNvXb+B1f6VRbnA9uSVOT01uA0L4zwCisgLrfaQXdbBF20DoDsDwIYEN+sQH0npQw9DIBAWgwiAhSxlnLSh5l4GlgKGkfKLgTTZHuHla0esFKGByLnGoeU8gCOjlIhYAFqBgBtmYzAMjHbyMuorG6yicoSXUZybIWjGy1HEo6NQGQi79VrCY2usBKBbGmGscYEANphIiVEh2ci06u0QC4zw49NB6FuO4IiD4yiWnUTSLIXwewhI-nEyJgxSDhOmPBGpCTZFOyPglU8sgbjKAcI8Kiec2msJGu9MoHJ2HmlZDceQBDYAAyjMvGMKo4zYxRJMhUGIVT7xgXiZ2LSO7kTGhUTyhiHjWARrffQZIhn1AqHkJwtE6IE1aPAaIgVghUKcUkAAtDYfCet8oUi7uRWs1o3l2g7EXVGFRvh5S-A0CZFAaAvPTkkQwyg2mSQpKjRmesGTFGsGkHW-VsLqDysUghEI1jwpSQgHICkTR1HNLgq4RF2ykUdJ5PKjNS7qAIftaqnpyUn1up4YgPY3Doy5D8J8JpmVOlennK4vYI7rxNhuPlCDVCMvyJwxw7CcHVD7mUnSpCoAqtLKkdQxB2wV1SH8OoREHR2keCoBQhLbxcn8vzRVNcgJhQ4lxZixqkrmltR7fK1F6g0SpPoTlCrNJAINVuTMIpar1QgP6m6zkvjkjZPkTykbby2o0KRG87Zay1HpHzeigCSDcogfVVNFxHSKDUISrQXNOT+2SK4RQVIir2CpKgqN7qY3vxTnWqwF49DWBUJeTk9h+rWhomah0LqJqOCLuM6NpVCHEKJqOs8ZqjA4qnajd2ENrRchbA4J49IPzZH1UQz+Fs4UKOoTdCGhoaSeT1qjRwORjnFAdGa+wrg9BXh0NoO926LZW2usfU8dqhUjLRRPSSl4h7tNHmRN0s7Pobv-IIkBO9Bi7qUl294X4riSRNIGk5mgH5vi0D2e85anmxvvSAw1NawDEe6geydUKZ2nrYbccaE9KzdkMLcCDQjeXPteYgds1otXMsvlktxtFB2bsETY6cWwxGQG42zbxbT0jPWfDca570pPaYsVY3dDgu29U0GyeotRtH9SDj28zNFLO4Y3qE+pRHZMIvk2q2+hLF2PGfDReo7D8pSYqVE8CtagsUp7IZ-peVNX9XNBSTQRh4sBagNUiJdmmW3m0LrLuzDpC5Oyq2NwfdshlomVMwLjjgvJAbbYDQvNW23ERg0e0j8GPPgKKoFrgMU0pf5aUTCKsHw9YJa5GjigagPC5leCrmMfBAA */
  id: "FeederParams",
  initial: "setup",
  context: ({ input }) => ({
    api: input.api,
    paramId: input.paramId,
    // Wether to save, test and return
    testAndReturn: false,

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
        next: {
          target: "loading",
          guard: ({ context }) => !!context.nozzleId && !!context.feederId,
        },

        set: {
          target: "setup",
          actions: assign({
            feederId: ({ context, event }) => event.feederId ?? context.feederId,
            nozzleId: ({ context, event }) => event.nozzleId ?? context.nozzleId,
          }),
        },
      },
    },

    loading: {
      invoke: [
        {
          src: "getInitials",
          input: ({ context }) => [context.api, context.feederId!],
          onDone: {
            actions: assign({ initial: ({ event }) => event.output }),
          },
        },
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
          src: "getParams",
          input: ({ context }) => [context.api, context.paramId],
          onDone: {
            target: "movingFeeder",
            actions: assign({ params: ({ event }) => event.output }),
            reenter: true,
          },
        },
      ],
    },

    movingFeeder: {
      invoke: {
        src: "headToFeeder",

        input: ({ context }) => [
          context.api,
          context.feederId!,
          context.initial!.x + (context.params?.offsetX ?? 0),
          context.initial!.y + (context.params?.offsetY ?? 0),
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
              context.initial!.x + (context.params?.offsetX ?? 0),
              context.initial!.y + (context.params?.offsetY ?? 0),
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
                params: ({ context, event }) => ({
                  ...context.params!,
                  offsetX: context.params!.offsetX + (event.offsetX ?? 0),
                  offsetY: context.params!.offsetY + (event.offsetY ?? 0),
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
          context.initial!.x + (context.params?.offsetX ?? 0),
          context.initial!.y + (context.params?.offsetY ?? 0),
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
                  context.initial!.z + (context.params?.offsetZ ?? 0),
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
                input: ({ context }) => [context.api, context.feederId!, "SuckStop"],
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
                input: ({ context }) => [context.api, context.feederId!, "SuckStart"],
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

      on: {
        save: {
          target: "saving",
        },
      },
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
          input: ({ context }) => [context.api, context.params!],
          onDone: "saved",
        },
      ],
    },

    saved: {
      type: "final",
    },
  },
});
