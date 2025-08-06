import { assign, fromCallback, setup, spawnChild, stopChild } from "xstate";
import type {
  ActiveProgram,
  CompileProgramArgs,
  CompileProgramComponentIn,
  Component,
  ProgramDef,
} from "@/bindings";
import { type Api, unwrap } from "@/lib/api";
import { makeActors } from "@/lib/state-machines/make-actors";

export default setup({
  types: {
    tags: "" as "loading",
    context: {} as {
      api: Api;
      active?: ActiveProgram;
      definition?: ProgramDef;
      amount?: number;

      // Component id -> feeder id
      feeders?: Record<number, Component>;

      // Component id -> where to find it
      components?: Record<string, CompileProgramComponentIn>;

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
      async loadDefinition(api: Api, programDefId: string) {
        return api.db.programDefs.get.query(programDefId).then(unwrap);
      },
      async loadFeeders(api: Api) {
        return api.feeder.componentsActive.query().then(unwrap);
      },
      async setFeederActive(api: Api, componentId: string, feederId: number) {
        return api.feeder.componentSetActive.mutate(feederId, componentId).then(unwrap);
      },
      async compileProgram(api: Api, args: CompileProgramArgs) {
        return api.activeProgram.compile.mutate(args).then(unwrap);
      },
      async stepOnce(api: Api) {
        return api.activeProgram.stepOnce.mutate().then(unwrap);
      },
    }),

    subscribe: fromCallback<any, { api: Api }>(({ sendBack, input }) =>
      input.api.activeProgram.subscribe.subscribe({
        on_data: (data) => sendBack({ type: "set.active", output: data }),
      }),
    ),
  },
}).createMachine({
  /** @xstate-layout N4IgpgJg5mDOIC5QAcBOB7KqCGBbAwursgJYA2YAdGethCQHZQDEE6DVjAbugNZVpMOAkVIVqtekwTd0AY2wAXEuwDaABgC6GzYhTpYJZez0gAHogBMAZgAclawEZLAVkcuX1gGzWXlgOwuADQgAJ6IAJyOlIHq6nbx1uouthEALAC+GSGCWHiExORUNHSMLGwclLL8lLnCBWLFkmUyDDwKxgw6qo66SCDIBkYqDKYWCH4h4Qi2XhEOc7a2lrZOEYH+WTkYeSKF4nKiRZRyABboBmDMHGaKOqaDhp1jVupplDZp1v6W6+qWaVSXimiH8b0oHgiES8czcXlsLi8WwGO3qRwO6KadAAtBAwAAzRjDdisdicNp8ASo-KYk60koQXEEomdVrtJQjbpaB5DZ79cYpaLWCLJfxLCK2H5pSwghBgryUZJQzwiwFQzbZFFCGn7KiHXUSHH4sCQMCoWCkyrVKnavaNOkGhnY42m81s+QctRae79R7E0b8yJLD7WL6WRxpdSOdJi2U-aLrGFwlwSwXIuo6+36+3oLhmrgkMAAd2Y2aKPv0TxGLwQjiS0X8jgRqUbXjSKesccRlFmEts0YRcRW6epduOZfEufzhZLsDAikoDHQAC9lxQKwNedXA7XHPDKF4ARFrK5-F5PI5HLLz+pFXFkm3++5h5qM2OMQap6gC8XmHOFy6eKoBufp8qA4x1lGMRNik6x7u2x7Xm2MSzC4YZpNGzhIq+o4NOOtLYLAhhQAwzomkBlrkjwNRvnhH72oRxGkYBZruh0nLetyvpbiYO6QQ2MEtvBHayp4t6xG8KTWCegKOCOtp0XqtITmA2JvpRVQUjRuHKbpupqaObGel0nF9JW-o1o4-jWT2-hpNZIrQtGARdvY3gSvCx7LHutjybsimUNgcjKHmBm2n+86BcFJB5iBPEBuBVjpD2IopD4qRpBEMphIgl62O8J5JCsHjCm8mQ4QpBHRaFb6UF+P6zooYDIHVDByGAcVVrxiUIJY-wfOeXh7n4dirJ2OW1n44m-N4iJWe4GF+WiBpBSFqm1bATXIBp1q1DpK3Veto6UJtzVGZ0XJmZuXUJeYryWANc3njYSzSbKEYBDEZ7hhKER+K4LhZJqS54vAvr7Y0PI3TW2LRrK2IuJQULKl8oYpi9ckVf59LNEwUMWTu0qyv2EL3mk55WeoXjqGKS2Zvhur42Bd0IJlsppF8HwuHEYoZY27bWHT75KQaZwXHOTPbj16xxp9YrPVEbZ2WhQsBSphqMnihIMAT5nM+M3jvMednWS4Z7Su2wITWC7wrM9vh9XEEqq3p9pOix5qS91LOmz2zhfPlzjxOothxuCdsjVNTu+Vjy1ZrS9Uzl7t0QVZiPxECvPWTYERdref1OGejjqH9JeC7H9P0ccjEkCRZGusnlluNE4YIoEvxijY14rAsHkSoCHipC7ouu0UYW7I3fHNx8MHt+syzjdM-jST2ixnqG-xeD8w8MYd4-CJPPW-O9lhbx833LxhUQvTv1d77VifFofPv+O97bp7MEZnsecTtrf4irRikdW0J0trPwNo2Sg80EQc3ymKGWE0IwYSRtGL4Pw0I-C3kDDIQA */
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
              target: "load-feeders",
              actions: assign({
                definition: ({ event }) => event.output,
                nozzles: () => ({}),
                feeders: () => ({}),
              }),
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
                feeders: ({ event }) => event.output as any,
                components: ({ context, event }) => {
                  const old = context.components ?? {};
                  const requestedIds = context.definition?.components.map((c) => c.id) ?? [];
                  const inFeeders = Object.fromEntries(
                    Object.entries(event.output).map(([feederId, comp]) => [
                      comp!.id,
                      { feederId: +feederId, params: comp?.feederParamId },
                    ]),
                  );

                  for (const componentId of requestedIds) {
                    if (old[componentId]) continue;
                    const inFeeder = inFeeders[componentId];
                    if (!inFeeder) continue;

                    old[componentId] = {
                      in: "Feeder",
                      feeder_id: inFeeder.feederId,
                      params_id: inFeeder.params ?? null,
                    };
                  }

                  return old;
                },
              }),
            },
          },
        },

        overview: {
          on: {
            compile: {
              target: "compile-program",
              guard({ context }) {
                return (
                  // context.definition!.components.every((comp) => !!context.feeders?.[comp.id]) &&
                  Object.keys(context.nozzles!).length >= 8
                );
              },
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
            "set.feeder": "assign-feeder",
          },
        },

        "assign-feeder": {
          tags: ["loading"],

          invoke: {
            src: "setFeederActive",
            input: ({ context, event }) => [context.api, event.componentId, event.feederId],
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
                components: context.components ?? {},
                requestAmount: context.amount ?? 10,
                programId: context.definition!.id,
              };

              return [context.api, args];
            },

            onDone: "#programCompile.active-program",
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
      },

      initial: "overview",
    },
  },
});
