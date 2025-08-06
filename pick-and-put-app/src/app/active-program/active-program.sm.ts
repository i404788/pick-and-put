import { assign, fromCallback, fromEventObservable, setup, spawnChild, stopChild } from "xstate";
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
  /** @xstate-layout N4IgpgJg5mDOIC5QAcBOB7KqCGBbAwursgJYA2YAdGethCQHZQDEE6DVjAbugNZVpMOAkVIVqtekwTd0AY2wAXEuwDaABgC6GzYhTpYJZez0gAHogBMAZgAclawEZLAVkcuX1gGzWXlgOwuADQgAJ6IAJyOlIHq6nbx1uouthEALAC+GSGCWHiExORUNHSMLGwclLL8lLnCBWLFkmUyDDwKxgw6qo66SCDIBkYqDKYWCH4h4Qi2XhEOc7a2lrZOEYH+WTkYeSKF4nKiRZRyABboBmDMHGaKOqaDhp1jVupplDZp1v6W6+qWaVSXimiH8b0oHgiES8czcXlsLi8WwGO3qRwO6KadAAtBAwAAzRjDdisdicNp8ASo-KYk60koQXEEomdVrtJQjbpaB5DZ79cYpaLWCLJfxLCK2H5pSwghBgryUZJQzwiwFQzbZFFCGn7KiHXUSHH4sCQMCoWCkyrVKnavaNOkGhnY42m81s+QctRae79R7E0b8yJLD7WL6WRxpdSOdJi2U-aLrGFwlwSwXIuo6+36+3oLhmrgkMAAd2YsDAikoLrxqB9+ieIxeCEcSWi-kcCNSba8aRT1llMPeYq8LjDaWjziRmozduO2eOufzhZLZYrDHQAC91xRawNeQ3A03HPDKF4ARFrK5-MOnI5+y51Iq4slu7ZHO4VunqTOMQaF6gC8WzBztu3K+nuJgHs2UYxO2KTrEePbnnGiKULMEqvqmcQflOX4NLOtLYLAhhQAwzomtWlrkjwNTTnhP72oRxGkVWZruh0nLeqBdb+o2UGtrBnYIb2sqeA+sRvCk1gXoCjifradF6rSwFgNi06UVUFI0bhSk6bqqlfmxnpdJxfTcXyoDjI4-jWah-hpNZIrQtGATIfY3gSvC57LEethybsCmUNgcjKHm+m2qW5aBcFJB5jufrmeYVjpKhIopD4qRpBEMphIgb62O8F5JCsHjCm8mQ4fJBHRaF06UH+AHLooYDIHVDByGAcXgQGFmvJYHzDl4R5+HYqx9jlTZ+GJvzeIiVnuGOflogaQUhSptWwE1yDqdatTact1VrV+lAbc1hmdFypm7vWEE9Qglj-P1s3DjYSxSbKEYBDEV7hhKER+K4LhZJqa54vAvp7Y0PLXd1iUINi0aytiLiUFCqNo+j1iLZmxwMmUUM8Qe0qyq+EJPmkw5WeoXjqGKWPfopur4wl4yZbKaRfB895KheSzwpjFX+bpWbnJcTP7rd6xxp9Q5+FE3Z2SOdMBcphqMnihIMATZni7D3jvOednWS4V7Sj2wLjWC7wrM9vj3XEEpK0LOOSGRrpg9rN2w0bqHOF8+XOPE6i2HG4LW8Nk3275AtLVmtL1UuYue5ZVnI-EQJipKPzCshD5-U4V6OOof1F-z2yVQaKuMSQJGu9Wicw5ZbjROGCKBL8Yo2P2KwLB5EqAh4qSOxXTsUGFuz17xTcfLBbfrMsY3TP4UmoYsV6hv8Xg-EPDEHWPwgTwevzvZYm8fN9QfRplY5R2Xgv7ate94HVeb-gnYHQ421nvT2qezBGV7njiD2bexwVoxUOraY6m0D63W+NEOaCJ2b5TFJLcaEYxwo0vt8Vw9kT4aiyEAA */
  id: "programCompile",
  initial: "loading",

  context: ({ input }) => ({
    api: input.api,
  }),

  states: {
    loading: {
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

                  for (const componentId in requestedIds) {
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
          invoke: {
            src: "setFeederActive",
            input: ({ context, event }) => [context.api, event.feederId, event.componentId],
            onDone: "load-feeders",
          },
        },

        "compile-program": {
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
