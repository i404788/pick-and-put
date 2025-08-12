import { uniqueBy } from "remeda";
import { assign, fromCallback, setup, spawnChild, stopChild } from "xstate";
import type {
  ActiveProgram,
  ActiveProgramNext,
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
      async stepTo(api: Api, to: ActiveProgramNext) {
        return api.activeProgram.stepTo.mutate(to).then(unwrap);
      },
    }),

    subscribe: fromCallback<any, { api: Api }>(({ sendBack, input }) => {
      return input.api.activeProgram.sub.subscribe({
        on_data: (data) => sendBack({ type: "set.active", output: data }),
      });
    }),
  },
}).createMachine({
  /** @xstate-layout N4IgpgJg5mDOIC5QAcBOB7KqCGBbAwursgJYA2YAdGethCQHZQDEE6DVjAbugNZVpMOAkVIVqtekwTd0AY2wAXEuwDaABgC6GzYhTpYJZez0gAHogBMANgDMlWwEZLAFgCcADnUB2a5dtOADQgAJ6Ijh4ujpQuAKyxHnax3vEesQC+6cGCWHiExORUNHSMLGwclLL8lDnC+WJFkqUyDDwKxgw6qo66SCDIBkYqDKYWCK72Tq6ePn4BjsFhCG6x9i7W1o7qseoeTsm2mdkYuSIF4nKihZRyABboBmDMHGaKOqYDhh2jiBvqlLFHLENsD-IC-ItwnYPDENpZ1LY3JtVt4PEd+ic6lcLtjGnQALQQMAAM0YQ3YrHYnFafAEmLyuJujOKEEJJLJHRabSUwy6Wg+g2+fTGW1ilkoHhSPnBEWsiUhCEcdjclCRfl2lm86nUzm86NqDPOVEuRokBOJYEgYFQsEpFSqdKEhoaTNNLPxFqtNq58h5ai07z6n3JI2F4XWMOSHkcbhc3ls2oRC1C4Xj4rcMdsgJSzhWLn19LOLpNLvd2FghigDA9lqJNrt1J41QNReuJeuZYrJCrNa9sB97V5Af5QcFwx+iojANRMbjCe1QRTiuVqrhGq1Os1BadrZxpvQXGtXBIYAA7sx2xRA-ovuOw5O5dPo7H44nF0tHLY0qqXJr1G5vDjJVY23U56jbRkDyPE9z1gMBFEoBh0AAL2Qq8RxvEMJ0cFJrEoSwIhnDxEksWI3AVJUXBhLYVh8BF4XiPUsgxHdwL3F0oNQY8z2YctKwYV0Bg4Bg3gw-oxxMe8YxSVVbEAuwomsBJ1EsCjvFIiVbGsJMs1cXZrFArFTUvKhOO488+O7ASSypETul6TChVAEUNhVMi5KAz94ghJcgTFSggWsFxdhcULSOcQznQg-dDy4mDmCs9BUCoABXBhLKrSBr3E29JOcqE3HsIK9jVNI5J8j84jw+FbFIhTtMzSLd2NRkMurT061tcpG1pGpCzYlrTTa3tOoHP1OmHBycqw+94XcSg-HcTYVMSDxyN8tbvAWyxSMBGxPCVQ5mJbAbBOihp8RbBtKhpZt+sZEyzooS7CzGjo+Sm4MnPMKxVgcZx3C8Xx-HfcIgS2sKlKo2IgN8JrTsekyXp3ZhrQwVAajIJRiSS3A+tYh7CaNZHTjeodtDEr673yxVtnFSUdhzTZVusCiYZcAK3E1YKomcHCMmO+7jKJi60aS5gACNsDkXhsqpvKfofSMZxfeckzZ38Fq5+Nlu5yw3Hh1q5GUQ8SeEZg4IQ6WTbAOWJNDGmtjsBxLC8BJVjSXwFWjAFE3UIKsyCuMDMFgmhuNkhTZbSgzPi2BFDAZAY4YORbcp+2JylSgtScXZc2fWIFXWaIubVGGyMBF9DfDm2zbwGPYvM5hktwKC7dyh3FaznOtmjfWC4VDMObcf2QbFNI7CY44w5da3I7AOu8djnj48TyhkuwMgrPwFLUGSuz047zOdmzpM8-7mNC987YYSzQq-z8QCp5YsCjdr6Pl9ghOk8UdB25mmm3cz59wOisBUfgYTBT8K7QCExdjV1nhHKOhZKCr2QNdB0+NX413novVB38yb+gpp9DOUk-ynwTH3f8OpiIKkAiqUuQVvDeE8BmWqCDrhz2QTufBidUZ7ySpjbGuMsFGUQe-FBaDCETWIQKI+ZD1KUHUOsGcqQbBKQVE4Bhqx-xyQiJKaMHDxBcIXtHFuUEMG3UdNg8RuCzFgFboeaRH05EAMVjYSYAMZjA3mBRNwKx8I30RD4JEhUjrTxsZwpBpjJHf3xBvLeVYd57zACJSxTZrFiKiRInhaD4lgE3tvXe+9FDOMmq476YwWH2BonJfWn5PwuEHkpGIo85L-giFzRwRiqAmLwXk3+6TeonTfnY2Jid8S-zKbI0c8jHbkJzufah+jwH61VG0hMOwR7AkyMxJCRJ4BBiFg0Cp1NFb4lZkuC5Si-a3MTGkHpZopBQFOQrMYv4-GPldq4V2iJ4j+OfiM4WRpXmdzGDsWI+E+4wy2MolYdgKKakhZDNatVwow0eYje4jxQUTniPYV2zgYXancMCCiGxojWC5nsHCiIoiAUxcySQbJSQMDcfLMFiAPA2BdgiEeSoqVZlsOSr8nNNRBX8P4rwaJQ6RPYh2ZlHVrSHMcmckUdUArAicEFfxtgXCg0VGkFUWplIpC-HqwFxzzoKoJMNJVNpcVkM2JquwlFdX6uTB+aEYrfC-kRDMGVESsnyvEJ-R1jtgYLVqikKMJFHCetTPNUeSk2ErUDS-YNg1Z5dh7PalV01KlWFIiqIlo9iK+Bhpcj8ntAmmo9haxlwKLotnDYraM1V9FBNdr+VSvktLpl-FS5ICQlQqUbcWXE+IxaoFbeq7lEpuWREClRD5vkdh4SpZqeN489haUeX0ltsy3Hgs1DEOSMoAKomUWzFUcQnARGCqKTY+ZZWZsoAelBYaj2FoQMOs9TNpJXqadfTWlbJSkSos4dhr6orGOif07+s7wzzW0lzPwKxYzaSvksCuDhQTbv8TA-d8H7GOLAEh2mWYYhdIIlmbYSJvYZnWX4S+fzy7EZyacXhyB8mFKScU1JigKNbHhBKbZdhJVc31RRFSJdB2+G5XJTwlqZ7ZLGbkuJv9hPbDwt4WUqaVjxmA0sLDrTFpAn0lmAWmQgA */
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
                  const assigned: Record<string, CompileProgramComponentIn> =
                    context.assigned ?? {};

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
              guard: ({ context }) =>
                Object.keys(context.assigned!).length !==
                uniqueBy(context.definition!.components, (c) => c.id).length,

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
            "step.once": {
              target: "step",
              actions: assign({
                error: () => undefined,
              }),
            },

            remove: "remove",

            "step.realignCurrent": {
              target: "step-realignCurrent",
              guard: ({ context }) => context.active?.next.type === "ConveyerMove",
            },

            "step.to": "step-to",
          },
        },

        step: {
          invoke: {
            src: "stepOnce",
            input: ({ context }) => [context.api],
            onError: {
              target: "overview",
              actions: assign({
                error: ({ event }) => event.error,
              }),
            },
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

        "step-to": {
          invoke: {
            src: "stepTo",
            input: ({ context, event }) => [context.api, event.to],
            onDone: "step",
          },
        },
      },

      initial: "overview",
    },
  },
});
