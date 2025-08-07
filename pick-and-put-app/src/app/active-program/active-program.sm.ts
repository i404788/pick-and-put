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
    }),

    subscribe: fromCallback<any, { api: Api }>(({ sendBack, input }) => {
      console.log(input.api.activeProgram.sub);
      return input.api.activeProgram.sub.subscribe({
        on_data: (data) => sendBack({ type: "set.active", output: data }),
      });
    }),
  },
}).createMachine({
  /** @xstate-layout N4IgpgJg5mDOIC5QAcBOB7KqCGBbAwursgJYA2YAdGethCQHZQDEE6DVjAbugNZVpMOAkVIVqtekwTd0AY2wAXEuwDaABgC6GzYhTpYJZez0gAHogBMAVgDMlWwEZLAFgAcAdltuAnJY8e-gA0IACeiM7WPpQ+jj7qtj5O-gBsjh4Avhkhglh4hMTkVDR0jCxsHJSy-JS5wgVixZJlMgw8CsYMOqqOukggyAZGKgymFgiWKfbJ7l6+-l4h4RNujpQuHinWbjaW6m5OPlk5GHkiheJyokWUcgAW6AZgzBxmijqmg4adY4hb6pRrI5rGk3CkXJZVrYXEsIuoQTFLD5wWDPK4wccBqd6tdLrimnQALQQMAAM0Yw3YrHYnDafAE2Py+NuzJKEGJZIpnVa7SUI26Wk+Qx+-XGjnUEMonhcPmsLmsHhcU3UllhCHF23WSK27gh6OsmLqTIuVCuJokRNJYEgYFQsGplWqDKExsaLPNbMJVptdp58j5ai0H36X0po1FEXlbkBHlWyOB1mskNsascwLW3kmB3U6njtkshsZ5zdZrdnuwsEMUAYXutJLtDtpPBqRuLN1LN3LlZI1drPtgfo6-KDgpDwpGv3VUZjcbSiaTB1T8OjEORcrcevcBuyWJdbbx5vQXFtXBIYAA7swOxRg-pvhOI1PNQrZwmFymwog3BL1uoUq5-08Nw5RSQs9wadtmSPE8z0vWAwEUSgGHQAAvFCb1HO8w0ndIlUoSxHDRHwwUsbwEiXFIUhjSFcxSCVgQLHdWwgg83Wg1BTwvZgKyrBh3UGDgGHeTCBnHExHziLYYlsLw-BfBJVU-dVHBcFx8J8JIlQ8JMNMcMCzhY00oOPDjYO47tq34mkhJ6PosJFUAxS2aIokzFIPHUDVPLVHwPMoNJkVzGVrGXPSmKLQz+JudjOMvHtkNQKgAFcGB4+LIFvUT73ExyIg8RwqJlSwCMTDZvDiNVpX8yilRsNcXAlfScXNa8qDS3tvXre0Kibelagi5lWsodqa0620B1kIdA20ETQwc8wrASaJ-3cNxfFWBUQVTJwqP2eTSM2MFbCa11IJa-FCVbRsqjpFsBvOh7GkuotBwDLoRzsrLsMfSZpmcWZvD8AIP2WTaYj-GxY082xbEa8LwMGxGTWevdmFtDBUFqMglFJdBUFwfqEces6ntbV7OgFT65ofXL1QlSwpUVWV5UVZVFOWZEGa2f8QpWoE4ZOImSyRp70bx5gACNsDkXhMupnKFqfaMX0kt9kx8tJKGBFbVJSWVxUyeGDOZaXlGPFGzmYeDENNkhjzlsTw1pjx4mqhrEm0pVgRBr81hCnM-zWlwVNh0Cjeat1bfN1tKBiszYEUMBkFjhg5DAB3sqdxWvABDynCcZwoaVNVg4Z+IdeC9z3JO-c2rkM2wAt4RY5M2LmES3BoIz77ndhyg88cAv-G-YulKVewGp59IDc8-wa8iqPG5jhOk+up1CeN81F6bvBKBX5ByeHGaqcdycc-7hJB7TYeJRSNVDhiOxB62f6lTceeTfru2l6LSgO+gtet1nSb0jl-aOv9-7HkPtNbu81xiQ3WIEFIBwoxOHymqKYZcQRpiBNzQi24dzIRJPAEM91GhCkzpOQkd8lKEmsDEDS+tVIaR2AkbcgsQGdmaEwChPdFYQnvuoDwDgn62ETHEPYnkP7EwoLwuBiBgr4VWK4b2yDVLWAwUkcG-5-DFRAkiaRwsWoPCeHImmis5T2EhP9VRG55RLm-FrbBsZ-zin-IbDhEcSZcKJCSckDA+HyyzuMVYVF8wKQKp5DyOwlwIm5qRJEIIEgbEMd48Qnoxp2jMQrMUAEnFTDIlsDy5ElKF2jAVeImx3LhOruHU6rEfHshGn2Lq2TgkRBsGsbWpECrqI2LEqi8T8yyjotCDxu5OENPEHHC8bScLaS5vmA4sRfBbDBKmAqwikxRAUn4XMx06m1yiuIZpmSSH2XMfA1w0R-rxHFMRceMJSn+HoZRSplEvB7FqZ4+pRkZE-z3HMx834qIEU8P8JUQIYZqljGsSerhFTOBsCqVJUy-mi1QBjIFtNC4MzWpCDYco-A2A0UpOS+TSLOV0ZCVFdcG471wNiixGx1gyXcIUtaWxUxRHWHYfYSR8yTBVIxH5Rzt4xxmeeJl4woj0JcGyg4ILOWkuWGIgE8I36eBzLDEEtLhpgIBWcPeidkDSq-Bpfy+yXZbDlARH2CAYZqVomI8RT9Ah6vFRAsAndjxmoQL4ZaVq1y2sHiXBqv53E+FUgkYCYUshAA */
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
      },

      initial: "overview",
    },
  },
});
