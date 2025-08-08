import { uniqueBy } from "remeda";
import { assign, fromCallback, setup, spawnChild, stopChild } from "xstate";
import type {
  ActiveProgram,
  CompileProgramArgs,
  CompileProgramComponentIn,
  Component,
  ProgramDef,
} from "@/bindings";
import { type Api, unwrap } from "@/lib/api";
import { matches } from "@/lib/matches";
import { makeActors } from "@/lib/state-machines/make-actors";

export default setup({
  types: {
    tags: "" as "loading",
    context: {} as {
      api: Api;
      active?: ActiveProgram;
      definition?: ProgramDef;
      amount?: number;

      error?: any;

      // Component id -> feeder id
      inFeeders?: Record<number, Component>;

      // Component id -> where to find it
      assigned?: Record<string, CompileProgramComponentIn>;

      // Nozzle nr -> Nozzle definition id
      nozzles?: Record<number, string>;
    },
    input: {} as {
      api: Api;
    },
  },

  actions: {},

  actors: {
    ...makeActors({
      async loadActive(api: Api) {
        return api.activeProgram.get.query().then(unwrap);
      },
      async removeActive(api: Api) {
        return api.activeProgram.remove.mutate().then(unwrap);
      },
      async loadDefinition(api: Api, programDefId: string) {
        return api.db.programDefs.get.query(programDefId).then(unwrap);
      },
      async loadFeeders(api: Api) {
        return api.feeder.componentsActive.query().then(unwrap);
      },
      async setFeederActive(api: Api, assigned: Record<string, CompileProgramComponentIn>) {
        for (const componentId in assigned) {
          const placed = assigned[componentId];
          if (placed.in === "Feeder") {
            const feederId = placed.feeder_id;
            await api.feeder.componentSetActive.mutate(feederId, componentId).then(unwrap);
          }
        }
      },
      async compileProgram(api: Api, args: CompileProgramArgs) {
        return api.activeProgram.compile.mutate(args).then(unwrap);
      },
      async stepOnce(api: Api) {
        return api.activeProgram.stepOnce.mutate().then(unwrap);
      },
      async stepRealignCurrent(api: Api) {
        return api.activeProgram.realignCurrent.mutate().then(unwrap);
      },
    }),

    subscribe: fromCallback<any, { api: Api }>(({ sendBack, input }) => {
      console.log(input.api.activeProgram.sub);
      return input.api.activeProgram.sub.subscribe({
        on_data: (data) => sendBack({ type: "set.active", output: data }),
      });
    }),
  },
}).createMachine({
  /** @xstate-layout N4IgpgJg5mDOIC5QAcBOB7KqCGBbAwursgJYA2YAdGethCQHZQDEE6DVjAbugNZVpMOAkVIVqtekwTd0AY2wAXEuwDaABgC6GzYhTpYJZez0gAHogBMAVgDMlWwEYbjgBzqA7ABYvHj+usAGhAAT0RHWwBOSMpLS0iA11dHADYPW2sPAF8s4MEsPEJicioaOkYWNg5KWX5KfOEisVLJCpkGHgVjBh1VR10kEGQDIxUGUwsESxT7Jxd3b19-INCrZMpfFMy42w9XFK9XLxy8jAKRYvE5URLKOQALdAMwZg4zRR1TYcNuicQt9SUayOawpBbqRwJKLBMIIRyQlKxKJeFIzSLOFKWVwnIZnRo3K4Elp0AC0EDAADNGKN2Kx2JwOnwBHjCkS7myyhAyZTqd12p0lGNeloviNfoNJo51F5LJRXB5rOpItYfAlLB5IjDwpCPJR0srrAk9hF1JYcQ1WZcqNcrRJSRSwJAwKhYHTqrVmUJLc12bbOSSHU6Xfz5IK1FpPoNvjTxhLwl5rK4gXs4nF3AlnFq4fFASlIjYAuonE5IuaWRcfTaff7sLBDFAGAHHeSXW6GTw6haK7cq7ca3WSA2m0HYCGukKIyKo2Kxn84Qmk5lXKmsUqIZYs-DIrr9dZDZ5krZTWWvd3Cbb0FxnVwSGAAO7MXsUSP6H6zuPzxPJ5ep9PrrORF49geKkSrWJYCbKtEJ7nE0PZspe163g+sBgIolAMOgABeWHPlOr4xnOjjeIilhuOiUTyp4pqbpYARysuCrShCaQzDB+K2k+VCIagN73swtb1gwvrDBwDAfPhQwziYH4ItYlCRLsmKLH4YIpLRrj2CkSqWEeGppPK7HevBF5XrxyECQODYifS4l9AMBHiqAkpbDEhq2PshoQSqgGblKMT5pEYKeKCkJ7kZZ7WghZl8Q+g6YagVAAK4MIJ8WQC+UlvjJznhCBiJePmWJYr4zi2JuEL2NuWyFTK+YeLpEVweePppUOgYtq6VTtky9Tls1UW2m1jYdc6o6yOO4baJJ0ZOeYVhFjEmLgVEmLLZkm4JvJUSZCtpopPCTVslxIklCSXZtjUjKdv1x13Va53lmOYY9JODlZYRH7TLMzjAgsPh+AEWYgfJZEHYceY7IcR2cfdzSPaezDOhgqD1GQSgUugqC4H1p4DadLVnV2z3dMK72ze+uVwtKsryoqyqqqaGp+RCCmouoRb7JErh2NkuS4njcMmfDyNY8wABG2ByLwmUUzl82fouKa-mumarHCUqAii2lBXE6SOD4MOtXIyhXgj5zMKh6FS6bYCy9JsZU-sSZeOoy3BWCMrler6yFdEgEBHmvjbkbtw2yQZtdpQPGxZbihgMg0cMHIdszQ7c5MXqRZSr4bt5pq6teM4Clu7peyKUXRzWKH4jh5H5bRzFFmJbgiH29ljsK5n-hONK-iotEWYovYrvLRBELSsCNdUHXYDm8IjdIfxsDx4niXYGQ8X4ElqCJXZacdxnipZ73ucDwXsKYl4eqpAbmSFfK+zT5Qs-z3glArwnl0erjsFsq-UdP7IBJhOaa5N04fh5o4BSRxbAygCFtRwWYSwKTsBEPwthUS6RBM-ABDcW6IW-tdT0f8homwjnPKOBCrwgKmu3T6VMII-XmJ4AGyxNx7llNuBIAIIh5i2Lg8h9dTwf1XiSdem8Gzb13mAcSRCOwkI4sbW2b8cZAPEWADeW8d570ULQ16YDRSHw-Bqew-k4G2CPOuBMWY0F6hmJ4A4lj3AohyPzTC5J4BRlulaIxDCFYknUurQJz9OQVD8XNSYMpkGeAcGg4iGQEwNUcM-LiETKYK0KqDZIWJUioj2JiLMml7Bgy3KkdErtjj8y7PjE6DwnioXSfLSYKoSk5OSKiAyhT1bOEhBsVyikgoQlcCHapPjKwckkNyKkDB-Fy07pMDpDg6JRG8sxWwG4elhTZoaZISooJglSZM+0zYxpNIWeECCiIQQzDIuPNwNhNrEQ2OXGYUo4FFzNGMwWsM-RTOGsOTq5yiIuEoDcjZzhXYPJWLCLc8kgq7P8gc7E3zSETNMkvO8wLZIKllLc-M0oRlRHSJuI8iJNKJmSA1Hm0QqmnB+ei1qVkRqnJdNixhEEYi-WlFEaIIFFJPOvtw5wCp5RYh5kc358MuzsoVu4Uibh3BxCNBsrwAE6I3wOhEOI2kki2ElYys6otUCyslOqWmy5AIGygh4PMFUDj9IOqaP2GCUmoqUWHIRlDyymsQCqXUQEFQRFpQdHmHCYgJjmHYTS8oDaCJUVHGOyFfUIENPJQNwJeUojcDCxAGQtL6QSLzFZ6p40UNUaIhOKapQapGW7U0ngnA+GQXAygSoZgHVuaCIudKBZos9Qm-BYBW5XmrUWdN+YHnRFBFBIersNilx8rqkVKQy3CPOJW5AGitFSJ0bIxQY7a08IbfrZt6sVTwtLk4w4CQqk5CAA */
  id: "programCompile",
  initial: "loading",

  context: ({ input }) => ({
    api: input.api,
  }),

  states: {
    loading: {
      tags: ["loading"],

      invoke: {
        src: "loadActive",
        input: ({ context }) => [context.api],
        onDone: [
          {
            guard: ({ event }) => !event.output,
            target: "compile",
          },
          {
            target: "active-program",
            guard: ({ event }) => !!event.output,
            actions: assign({
              active: ({ event }) => event.output!,
            }),
          },
        ],
      },
    },

    compile: {
      states: {
        choose: {
          on: {
            next: {
              target: "load-definition",
              guard: ({ event }) => !!event.id && event.amount > 0,
              actions: assign({
                amount: ({ event }) => event.amount,
              }),
            },
          },
        },

        "load-definition": {
          tags: ["loading"],

          invoke: {
            src: "loadDefinition",
            input: ({ context, event }) => [context.api, event.id],

            onDone: {
              target: "load-assign-feeders",

              actions: assign({
                definition: ({ event }) => event.output,
                nozzles: () => ({}),
                inFeeders: () => ({}),
              }),

              reenter: true,
            },
          },
        },

        "load-feeders": {
          tags: ["loading"],

          invoke: {
            src: "loadFeeders",
            input: ({ context }) => [context.api],
            onDone: {
              target: "overview",
              actions: assign({
                inFeeders: ({ event }) => event.output as any,
              }),
            },
          },
        },

        "load-assign-feeders": {
          tags: ["loading"],

          invoke: {
            src: "loadFeeders",
            input: ({ context }) => [context.api],
            onDone: {
              target: "overview",
              actions: assign({
                inFeeders: ({ event }) => event.output as any,
                assigned: ({ context, event }) => {
                  const assigned: Record<string, CompileProgramComponentIn> = {};
                  for (const inFeederId in event.output) {
                    const inFeeder = event.output[inFeederId]!;
                    if (context.definition?.components.some((c) => c.id === inFeeder.id)) {
                      assigned[inFeeder.id] = {
                        in: "Feeder",
                        feeder_id: +inFeederId,
                        params_id: inFeeder?.feederParamId ?? null,
                      };
                    }
                  }

                  return assigned;
                },
              }),
            },
          },
        },

        overview: {
          on: {
            compile: {
              target: "compile-program",
              guard: ({ context }) =>
                Object.keys(context.nozzles!).length > 0 &&
                Object.keys(context.assigned!).length ===
                  uniqueBy(context.definition!.components, (c) => c.id).length,
            },
            "set.nozzle": {
              reenter: true,
              target: "overview",
              actions: assign({
                nozzles: ({ context, event }) => ({
                  ...context.nozzles,
                  [event.nr]: event.nozzleDefId,
                }),
              }),
            },
            "assign.component": [
              {
                reenter: true,
                target: "assign-feeders",
                guard: ({ event }) => (event.placed as CompileProgramComponentIn)?.in === "Feeder",

                actions: assign({
                  assigned: ({ context, event }) => ({
                    ...context.assigned,
                    [event.id]: event.placed,
                  }),
                }),
              },
              {
                reenter: true,
                target: "overview",
                actions: assign({
                  assigned: ({ context, event }) => ({
                    ...context.assigned,
                    [event.id]: event.placed,
                  }),
                }),
              },
            ],
            "ignore.unassigned": {
              reenter: true,
              target: "overview",
              actions: assign({
                assigned: ({ context }) => {
                  const assigned = context.assigned ?? {};
                  for (const comp of context.definition!.components) {
                    if (!assigned[comp.id]) {
                      assigned[comp.id] = { in: "Ignore" };
                    }
                  }

                  return assigned;
                },
              }),
            },
          },
        },

        "assign-feeders": {
          tags: ["loading"],

          invoke: {
            src: "setFeederActive",
            input: ({ context }) => [context.api, context.assigned ?? {}],
            onDone: "load-feeders",
          },
        },

        "compile-program": {
          tags: ["loading"],

          invoke: {
            src: "compileProgram",

            input: ({ context }) => {
              const args: CompileProgramArgs = {
                nozzles: context.nozzles ?? {},
                components: context.assigned ?? {},
                requestAmount: context.amount ?? 10,
                programId: context.definition!.id,
              };

              return [context.api, args];
            },

            onDone: {
              target: "#programCompile.loading",
              reenter: true,
            },
            onError: "compile-error",
          },
        },

        "compile-error": {
          entry: assign({
            error: ({ event }) => event.error,
          }),
          exit: assign({
            error: () => undefined,
          }),
          on: {
            back: "overview",
          },
        },
      },

      initial: "choose",
    },

    "active-program": {
      entry: spawnChild("subscribe", {
        id: "active-program-sub",
        input: ({ context }) => ({ api: context.api }),
      }),

      exit: stopChild("active-program-sub"),

      on: {
        "set.active": {
          actions: assign({
            active: ({ event }) => event.output,
          }),
        },
      },

      states: {
        overview: {
          on: {
            "step.once": "step",
            remove: "remove",
            "step.realignCurrent": {
              target: "step-realignCurrent",
              guard: ({ context }) => context.active?.next.type === "ConveyerMove",
            },
          },
        },

        step: {
          invoke: {
            src: "stepOnce",
            input: ({ context }) => [context.api],
            onDone: {
              target: "overview",
              actions: assign({
                active: ({ event }) => event.output,
              }),
            },
          },
        },

        remove: {
          invoke: {
            src: "removeActive",
            input: ({ context }) => [context.api],
            onDone: {
              target: "#programCompile.loading",
              actions: assign({
                active: () => undefined,
                definition: () => undefined,
                amount: () => undefined,
                inFeeders: () => undefined,
                assigned: () => undefined,
                nozzles: () => undefined,
              }),
            },
          },
        },

        "step-realignCurrent": {
          invoke: {
            src: "stepRealignCurrent",
            input: ({ context }) => [context.api],
            onDone: {
              target: "overview",
              actions: assign({
                active: ({ event }) => event.output,
              }),
            },
          },
        },
      },

      initial: "overview",
    },
  },
});
