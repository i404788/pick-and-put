import { assign, setup, stateIn } from "xstate";
import type { CaptureArgs, FeederAction, FeederParams, ImageEntry, NozzleAction } from "@/bindings";
import { type Api, unwrap } from "@/lib/api";
import { makeActors } from "@/lib/state-machines/make-actors";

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
      imageRef?: ImageEntry;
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
  actors: makeActors({
    async saveParams(api: Api, params: FeederParams) {
      return api.db.feederParams.put.mutate(params).then(unwrap);
    },

    async getParams(api: Api, paramId: string) {
      return api.db.feederParams.get.query(paramId).then(unwrap);
    },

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
  /** @xstate-layout N4IgpgJg5mDOIC5QDEyTAJwAoEMM4FtYA6WMAFwFcAHAYgDswAPcgbQAYBdRUage1gBLcoL70eIJogCMAFgAcxAGzsAnAGY17AExKlAdnZLZAGhABPRNuvF2AVmPzpR-dNV352gL5ezqdNh4hCRkVHShHNxIIPxCImISUgjS0nayxPrqsupO6urumdpmlsna0srsebIemary+mU+fmgQmLj4RMQANnw4EIL0ULQQYmDEAwBufADWY-6tgR0kPX0DUAiTfADGOPH0kZESscKi4tFJcvLp1o529kra6gbFiE7Edtrs7M6yckr10iaIHmbSCnRW-UGw1G43oU1mxBBi2C3V6kPWmx2e1Ysk4h2ixz2iUQH3YxG0Tmk+g0mjSslULwQj3U5NkSg87EKX1cdiBSPaKIIfAmayR0MYsPhcxaoKWxCFIsGSI2cO2u1OBy4RwEJwS50QqmkSnJWW0snN+gchqUjO0djsxFUmWk+Xk9h0ZXUfJlyM6fAAZv7QgANACaxB21CoGFFPvFY02CP5YJIAaDFDDEZwUcoMaVPpVUyxGq4+N4OqJ+qZ+kUqiMdu+OjSH1MFisanSrgpdfkTtUSlU3oCAr9gZD4cj0djAVomAwfAwxGoXV2-oXBERPpHqbHGYn2an+YChbV2NLWoJFdOxIQNYdrnq6kesjKCmktrtqnen7c2mpKTSIcFm3Yg03HYgJhwLpBAgXYwAAeV3chaFCUCkLDMsYivPVQCSP9a3rO5nDtaozVtaR6mUPQ1ENfIiN5XxgS3FM0PTchM0g6DYPIBCkNoPoIFY8dMMJa8q3wx1CMbEiWw-eQWSUNw5BdCiGnUBjmmHFiwL3CCoJguDELYhhmDYC9yziMTcJkaxygeek7RdeQripW07jJJ9Hg8FJqTooDZRRHT2PDTiDJ4ozQloSdczAETsLOazqwIh4iKbUjWxKR5qXeNT+2cF1sn0fzfR3NjM2ivMoGQHBBC6SBaAwCgMHMOLLJwyQDTKclVMMF8n2MIo2yZT4vybVR3DNOxVEebxGOTOUFTWAA5PgAC9Vrq+NJRmaUtIW4VlrWjawBPYsxE1KILN1BKOoQB5GTcIxHQeZz5A8JQcmKkCgoALWIegjrq4gaBQnAJli8ysLam6Lkc4gsieOsnns34HrZFlpG0VRsnUZ1bi+7SkL+gH1qBkGAHccFgHjWuum8skUVIUpGqazQ+tG6gyTH9EtOx1CpBQvTm5i5V+-7AbGEGKohy6obpqsGeIJm7RZ6b0YelJyk-B5scbXyCdFonxdJyW6BJ47iHIPgoCgOracrRLFeV0l3DV9mhpdPniDZClKgpaxxoNwKjfNoGRnJ+gGAly3rdtmXtWhm9fhZK5cfyF1sbep4Hs0bRnopakzUNFwg9HNjiej8PI9Q377as26pq-O4eacDtdCyB6ZtsNQpuU-QDEA4W9uD8vjYtqvaEp6n48vROq378oHDZo1zX54wc8Mbq-w8KbPFSIqh+AwnR9DsYJ+luv2qSBf3nsxTjGyFec7cLm-39j6nzZUvStCCuTeIKeIgoQjAlImXaR9DYn2joAtYp11TnXPLLUSV8bJ2HKAjAclQ9BmlRh7NBCksZslkEYdk+QlDfyEhQP+FsKqHRNltMBm5h5l1-mPIGtDBgrRNnAs8eJIbIJhogG+S82Qr0fuvIamdbAOAUNjFuvx5AULFv6H0EYehkAgLQFRAQY42ztvw+K9MXzwzrA8ZwORDQZSEdlWQzp6T1n0NkJRRttELFAtQMAkdXGYF0XHS+giECmhMfWcxvY5CMgaLWZ0ql8IfGcaPWAlAtjTDWOMCAm1EnJNSVbPRM8roO1ukE-s9QBzEL-MXOwD1XDGkxu4VI7BZGGAPppCBI9WGZJSYMUgSTpgoR6dk2O+ikGGKrMQxQ7IXq5ypP3KxyQ9AOh1goWxchOR1AobAMGawGGqiTCLFEGzFQYlVGdfY6g+HDLnolI0aDySVHMf3HQ8l1Bo2MMoQhdhDA6F-D4RiANWjwGiPNYICd5aJQALSuSGmCh0fY6j1DqBYqkg5D4BU6KEGgIKClJFscoYhHJMhdm8jaIa1g872mMAYHmmd1IUIhGsTF9ckiaC-PzM0Tw7j8xrMSkoSLvbOgsVjbGDhyEopKvKA6R4FgMpQXdfsSszTORxl880tp+Z8v5qI4w-c7TNKYswn+e5pUBPyLabkW9Ci6BUP8IWLTUUGuClmHMlUkRGpvB8Fk1J-hpEtKaBkJK3BfnNLoF8L53B81kPE8CoVuK8TYq6qs9RyJ-gqIpRF7ddVApYbpDhVUap1QgPGq53wvy6HtDzMorsBwfipBUDQqRDROGsBQxanCJaFtunIYhJocbZA+Q5d8HtnJ5x9j2Zk8ldCRqoe2plA6Sj2hZE6fmahNZPkDqK76Ic22z1BbdakjJ5AqHeDI3GmM0EfNmrasVYtT7A2oNOmy+g0bVHeGydgTgBwHv7DavVrSs3kGoWHPgEd70IA+Q6YhDwe6CwbTnJ8+dai9jev2DSP67WUP-WwsYMDBggf7HnNQvZRGFwPZUj2r63nY2fHUakDhJ0YZvTmrhx1cOHsKmyRSPlHwPS0BkKawrvgEozXsv9f1vEYBA3uoaxhyi2LXn8Yhchv2ZvtaJ1RWx1GQBA9zCJXbyXhpkXaD6dHVM6L4B4m6Ai3X-G6vUBTnwzQpB0yye4+mBoOCU8JlT3Ssk4e3VioRfqeUfMZljfqb6yjUmM95zpUA0l1S03+B6lKt6eGKboK4Qn9Xob+h01JHSQMfJLcUw000+aOMCzIAwX4uypf+Ol2x6zNm+fyYymQ5oyTPiqOpcrZQ0bfHlUKh4ji3oeEa+DAtfnWvJHkg6Zw01FIEYPbMv4edcbYyfPcWx9QfleCAA */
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
