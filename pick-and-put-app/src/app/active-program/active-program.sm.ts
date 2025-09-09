import { uniqueBy } from "remeda";
import { assign, fromCallback, setup, spawnChild, stopChild } from "xstate";
import type {
  ActiveProgram,
  ActiveProgramNext,
  CompileProgramArgs,
  ProgramDef,
  RunContinuesState,
} from "@/bindings";
import { type Api, unwrap } from "@/lib/api";
import { assert } from "@/lib/assert";
import { makeActors } from "@/lib/state-machines/make-actors";

export default setup({
  types: {
    tags: "" as "loading",
    context: {} as {
      api: Api;
      active?: ActiveProgram;
      continues?: RunContinuesState;
      definition?: ProgramDef;

      error?: any;

      compileArgs?: CompileProgramArgs;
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
      async loadFeedersAttached(api: Api) {
        return api.feeder.getAttached.query().then(unwrap);
      },
      async loadNozzlesAttached(api: Api) {
        return api.nozzle.getAttached.query().then(unwrap);
      },
      async compileProgram(api: Api, args: CompileProgramArgs) {
        return api.activeProgram.compile.mutate(args).then(unwrap);
      },
      async saveProgram(api: Api, args: CompileProgramArgs) {
        return api.activeProgram.saveArgs.mutate(args).then(unwrap);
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

    subscribeActiveProgram: fromCallback<any, { api: Api }>(({ sendBack, input }) => {
      return input.api.activeProgram.sub.subscribe({
        on_data: (data) => sendBack({ type: "set.active", output: data }),
      });
    }),

    subscribeRunContinues: fromCallback<any, { api: Api }>(({ sendBack, input }) => {
      return input.api.activeProgram.runContinuesSub.subscribe({
        on_data: (data) => sendBack({ type: "set.continues", output: data }),
      });
    }),
  },
}).createMachine({
  /** @xstate-layout N4IgpgJg5mDOIC5QAcBOB7KqCGBbAwursgJYA2YAdGethCQHZQDEE6DVjAbugNZVpMOAkVIVqtekwTd0AY2wAXEuwDaABgC6GzYhTpYJZez0gAHogBMAVgDMlWwEYb69ZccA2dR9u2A7AA0IACeiI4AnJYALJQRtuq2ABzuno6JAL7pQYJYeITE5FQ0dIwsbByUsvyUOcL5YkWSpTIMPArGDDqqjrpIIMgGRioMphYI0fZOLm6e3r6BIYjhdpRRHj7xUbaWXtGZ2Ri5IgXicqKFlHIAFugGYMwcZoo6pgOGHaOIHtbqlNaO1m+20cfki-yCoXGCUclD81ksiUSzkcIOsUX2-UOdXOpxxjToAFoIGAAGaMIbsWCsdicVp8ARYvJ4y7M4oQImk8kdWAtNpKYZdLSvQYfPpjRzqeGURJ+KLhWWSvygvy2CFWBL2GyWSLhRIeNa6vwY2pMk5UM5myjoLhgVBcEhgADuzAtDRefTeFJGYrC1lBDnCkvCnjs6mWC0hjiS1ko4Si2oliSisqia2NjOODRZluttvtTuYsGwNvd+new0+CE8HkSf3C-mDccDtiiiTVVY8utW8eW2psfpB6aEpqzrouubtDudsDAimzDQAgqgoLBS-0RRWfVWkTDLDtrHZLOpHFE3G3Fh31DEnM4kq25X4ZUOjvULmPxBP886SFAGOhUFQACuDDYLAhi-pAa6eqKoDikqvynh4lgqnuR5RPC7YAuota2NYiRngeESROiWSYsOmZvsy75gASJq4NSFRVAy5GvrilrUbRGa8vI-JqFoUEbiYW42JMzg-DMXgbJhAJ+N2fb-Kme4ns+2LsVReKceRzC2hgqA1GQSgkv+uA1BmrHmupZqaUc3HtAK-FCh6gnerBYSSpY0qyvKp5+sqqoXgCnixGGHiPjYiLIUapF0eZ84XEWNrWcIDG0jw1QxZZWYJTRdG2bxnQOb0ZZepWEpSjKD4+Uq8r+ZGyS-J22rrNEOx+PqKkjpRlrZUleDaagun6YZxmmSxmXxcWOVcbIdl8dojnFTB5hueVXkKr5NWYYC9heOE3zxhEJ7YR1FFsaOGk6f+zAAEbYHIvACeWQmuVW8IxE1iTBv4iQtrVvrxpQnbxAkiQHuhJ2xdREiEkoih3VckApZUdLpWZ43iGyBKw-DkB5R0gpFeuT0uctVbITEgZIUh3g+B4IKYfW4Sxlsbh08GSpptFaNqZamPY9ciPlKl9KjS+6P4uy-MIxAeMCj0j0lVuALRJQH1fY+v3tkeUrrHtCRolserWBDzJ3coiV0YWs6UGbJAlgtROKy9ZWTAiJ41rKfrIe2SJ-K4rjeQmCQm5atsWxmVo2pOBawIoYDIFaDByGACtLWMcK-H40LwvC6hZ9h7ZrDCOpwuhin4d4IdZmHU3kZHeZTswAG4Lmqebi9GewtnWp56456QsGFPeJYthAjWjNVxcNe9SZn6N7H8eUAB2BkD+DD4IBA1gAwzwO9B7ek53WdODnR75-3K04dYyzrKP+FtVFBxjaHcjm7XRz19H05xwnijoG3z1D4-C7ifHu592xIVrIheIu09yj0sJPcQ086KUAXsgJGTFRaqWrq-O279hCoJ-rLOaACSbimQpnBI0Q0h7XwtqdsXlYzajantHYuFcKIKoMgiOaD+qDWQAZRQRlUAmQyi-N+M9CHx2IQVeahN96APIX4DyV5OxuASPWCIF8EBOCZssJwSFohU2wrYThNtcHhzrs3XMGCUbMTFuIvBkjrE2hkQTYUxNKwTAcGJVw7hJLzC1kRAMdN8KfU7OEcIZjuF1zQQSZeq9fwby3jvWxaV7HYKnhY-BeApHIHiWAFea9kkAR3m4wqHinaH3rMFOMzhvBxgPBGJY3xVhzDDPheIe0PDROyZIuJf80kizETgiRKCBnoHKXIypacwgUJAdQ8JdDwgQO1LGOYaQ2p5wlAgjEf5iTwA9NzBoMyD5jAJB4dsBIYyRMiZ7fccp4ymK5s-LMbJSinMUYgeM0kAaRL7N8eEyikJmOop8sh3zliqyRCPeEYJ9RRkwtqKBPZ9zVVBqCqiNw7jgsrGiTUMLcLyQRVrSUFNQTwkCqeGUxsXkOPOrzSQHIyQMC9IcxaZzEBIg8A4I8CIjxXiPJci8R4nCrApW4Pad8ESYpzFHL8uKlY-SZrYSmSFliRLRJhLOMYdipnvCCPatKn70q6gyhoM9FUvXwjy9wMpHyGy2HTTCaxay6gNCeEEUZHyyqypNS1TlPFbmSDGR8yJ4xgzlI4bVKo-ihTjC2EMAISImsyWdM1hQCSXVQFa0mzg4yqyjP8QMiJ6naKwjyxqcZZT4TRNfX1Fw+aKDhgLCAubyF01iICHYCIIpRhWSKhIslwlRlLYiPwKJeljIzO2xAQLVj+DlMkFs1885bSZuhJwyYs6dgPFOpxKC55OlnQgP0MYtheWXehQMzSqyCr+MmEGn1tg-B6XStNXC+njJ-iek8cpAZhmvd4CdkR2zXxjLhHwOxES+E+imsipqkFfoji4sAv79arEiCPFsyR9Sgh9sGdZkDNX4scPuyxH84kJOKZvUpih0NHmlJTUG6w2qdMwjMZm2o8ITp+JEN9qbOpIenbEn+BI-7ocBLCTZn0Txwm+Norw565iwrYW4Z5mQgA */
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
              target: "load-definitions",
              guard: ({ event }) => !!event.id && event.amount > 0,
              actions: assign({
                compileArgs: ({ event }) => ({
                  nozzles: {},
                  components: [],
                  programId: event.id,
                  requestAmount: event.amount,
                  rotate90: event.rotate90 ?? false,
                }),
              }),
            },
          },
        },

        "load-definitions": {
          tags: ["loading"],

          invoke: {
            src: "loadDefinition",
            input: ({ context, event }) => [context.api, event.id],
            onDone: {
              target: "load-attached",
              actions: assign({
                definition: ({ event }) => event.output,
              }),
            },
          },
        },

        overview: {
          on: {
            compile: {
              target: "compile-program",
              // guard: ({ context }) =>
              //   !!context.compileArgs &&
              //   Object.values(context.compileArgs.nozzles).length > 0 &&
              //   context.compileArgs.components.length >
              //     uniqueBy(context.definition!.components, (c) => c.id + c.value).length,
            },

            save: {
              target: "save-program",
            },

            "set.compileArgs": {
              reenter: true,
              target: "overview",
              actions: assign({
                compileArgs: ({ context, event }) => ({
                  ...context.compileArgs!,
                  ...event,
                }),
              }),
            },

            "ignore.unassigned": {
              guard: ({ context }) =>
                Object.keys(context.compileArgs?.components!).length !==
                uniqueBy(context.definition!.components, (c) => c.id).length,

              reenter: true,
              target: "overview",
              actions: assign({
                compileArgs: ({ context }) => {
                  const components = context.compileArgs?.components ?? [];
                  for (const comp of uniqueBy(
                    context.definition!.components,
                    (c) => c.id + c.value,
                  )) {
                    if (
                      !components.some((v) => v.compDefId === comp.id && v.value === comp.value)
                    ) {
                      components.push({
                        in: "Ignore",
                        compDefId: comp.id,
                        value: comp.value ?? null,
                      });
                    }
                  }

                  return { ...context.compileArgs!, components };
                },
              }),
            },
          },
        },

        "compile-program": {
          tags: ["loading"],

          invoke: {
            src: "compileProgram",
            input: ({ context }) => [context.api, context.compileArgs!],

            onDone: {
              target: "#programCompile.loading",
              reenter: true,
            },
            onError: "compile-error",
          },
        },

        "save-program": {
          tags: ["loading"],

          invoke: {
            src: "saveProgram",
            input: ({ context }) => [context.api, context.compileArgs!],

            onDone: {
              target: "overview",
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

        "load-attached": {
          invoke: [
            {
              src: "loadNozzlesAttached",
              input: ({ context }) => [context.api],
              onDone: {
                actions: assign({
                  compileArgs: ({ context, event }) => {
                    context.compileArgs!.nozzles = Object.fromEntries(
                      Object.entries(event.output).map(([nr, nozzleDef]) => [+nr, nozzleDef!.id]),
                    );

                    return context.compileArgs;
                  },
                }),
              },
            },
            {
              src: "loadFeedersAttached",
              input: ({ context }) => [context.api],
              onDone: {
                target: "overview",
                actions: assign({
                  compileArgs: ({ context, event }) => {
                    for (const [feederId, compDef] of Object.entries(event.output)) {
                      assert(compDef);
                      const [compId, value] = compDef;

                      if (
                        context.definition?.components.find(
                          (c) => c.id === compId && (!c.value || c.value === value),
                        )
                      ) {
                        context.compileArgs?.components.push({
                          in: "Feeder",
                          feeder_id: +feederId,
                          compDefId: compId,
                          value,
                        });
                      }
                    }

                    return context.compileArgs;
                  },
                }),
              },
            },
          ],
        },
      },

      initial: "choose",
    },

    "active-program": {
      entry: [
        spawnChild("subscribeActiveProgram", {
          id: "active-program-sub",
          input: ({ context }) => ({ api: context.api }),
        }),
      ],

      exit: stopChild("active-program-sub"),

      on: {
        "set.active": {
          actions: assign({
            active: ({ event }) => event.output,
          }),
        },
        "set.continues": {
          actions: assign({
            continues: ({ event }) => event.output,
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
