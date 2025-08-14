import { uniqueBy } from "remeda";
import { assign, fromCallback, setup, spawnChild, stopChild } from "xstate";
import type {
  ActiveProgram,
  ActiveProgramNext,
  CompDef,
  CompileProgramArgs,
  ComponentFoundIn,
  ProgramDef,
} from "@/bindings";
import { type Api, unwrap } from "@/lib/api";
import { assert } from "@/lib/assert";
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
      rotate90?: boolean;

      error?: any;

      // Component id -> feeder id
      inFeeders?: Record<number, CompDef>;

      // Component id -> where to find it
      assigned?: Record<string, ComponentFoundIn>;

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
      async loadFeedersAttached(api: Api) {
        return api.feeder.getAttached.query().then(unwrap);
      },
      async loadNozzlesAttached(api: Api) {
        return api.nozzle.getAttached.query().then(unwrap);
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
  /** @xstate-layout N4IgpgJg5mDOIC5QAcBOB7KqCGBbAwursgJYA2YAdGethCQHZQDEE6DVjAbugNZVpMOAkVIVqtekwTd0AY2wAXEuwDaABgC6GzYhTpYJZez0gAHogBMAVgDMlWwEZLAFgAc6gOwBObwDZLS28AGhAAT0RnT2tKP28gt2tPFxdLR28AXwzQwSw8QmJyKho6RhY2DkpZfkpc4QKxYskymQYeBWMGHVVHXSQQZAMjFQZTCwRXeydXDx9-QJDwxG87Shc-P3d1N29bNz91TOyBjDyRQvE5USLKOQALdAMwZg4zRR1TQcNOscQ-a3UlGsjms1jcyU8jjc4MsoQiCBBqzclgOM0s0LBLiyOVO9Wul3xTToAFoIGAAGaMYbsWCsdicNp8AS4-KE25skoQUkUqmdWCtdpKEbdLSfIY-frjDzeSieHbqGw7FJePxwyK2VyUSxOOV+KF2AJubEnISsi5UK7myjoLhgVBcEhgADuzEtjQ+-S+1NGksiLmiDnR6kcnkOoZssKWCOs3kclAxbkc6Tse0cfmNdTNjXZVptdodzuYsDAikoDHQAC8KxQPfpviNfgjLD5Yn5bLs9YkUds1Qj3FMXCs0yt4rsscdM+ds26bnn7Y6XdhYIYoAwc4MOAx3qLPeKG76m4PKP5tgDgSlIb3HHtPA5-LZ1AF1O4fBmWVObjPxHOCy6SKv0FQKgAFcGCXFcOAgWsBj3EwD2cENKEOWw4k8A40w1K8gjjFIHxWFwAXWdY31ND8CStL8wGJSc6UqapmVIhpPzZSjqPfAV5CFNQtGgr0JVAcYbCmZwtjmAIgivEFbxSII0MsLwdhREiziY8jp0JNjSOYO0MFQWoyCUclANwWp31Ui0WI0ycOI6YUeJ3OtvUbKF4mPXxoRSZF-CvdYZTbTFdmsNsNksZS8QoyzzWJHTAOYAAjbA5F4XjYJ9ASrHUBU3N8OUuxcdJI3hRx8pla8Y3yuxvAIgiwqzZirU5YklEURK7kgWiGR4GpJ3M9cbka5rWsgGyuK6ey+kc-jzEQdRe3UWqyIshrJCaxQWvudqKk6plTMYyLswGtahogEbOh6bQHJg+s4PShBZqjeaJzMtlEuUW1NLOIsS0oV6SFtFLrrS6aEXUVYNUTIL9l8dRbGsXtEyBTLMtSWNQTidMnr2q1fveydrVtedC1gRQwGQa0GDkMAAacg9okBUMnHbPVbHbJxe3WONR0hLwkmsCMFt6nGqLxn8F2YIDcDzampvGOnZRh69-GvVnHF7WMXGPR98pKqr-gxnEsezIWPuEfH8zF4nScoIDsDIf8GHwYDUCArdpf3W65YZxXmZVq9QbcBwY02FwFX+cGBZeuQ3uF98zcJl1LbJxR0Ddm7gc9hWmeV3ZVajQ01kfWwfFBR9PCCCPsajv6Y9IyhE46qpGW657K+jk28DrknkFOuyLomq6aduqJ6YV8F8r8DxXF7ZIZVHCfvE8OUL1sCujar3HY-rmK9OQAzFCM1ATJ6yO27xxOe+4vuxUB5zm0sJDfI2DyJ8X3snFnuxit8QIUL8TxV5uMbPGEs8wN3ortFSJ9q7txMiA20F8xpX13DfA8kwHAiVmL4cS3kowhmfA4RIconD7G1HsAB4ggGby7sSG2dtVyO2dmALcYCm4MUga3aBZ9qG0Ptgwl2igEEin7nxd26ddiUEcMhTwRdkhtmDGrf4Bc2yBGDG2ReK9MbsLXqfKhpNiTJxYV1Nh4VtGcN0cgfR6BBHjWvoPYGw95bEOSGmSeLhewBFnoXbU8QgyBCyMccsZJ4Cehbo0WxMtEDEhwfCYkIYNa+BytsbwwYbApHIUSKQUBwmiPGKkSSqQ3IPj5gqQuyR0l9QoNktO4xiTuF7MScEawEm-xBBqIO5TKK3AeE8KpQNxjWBcPYdECFtjtjLgqK8SRbyg2bGhdY0QgihU0SY+qB0VpkkpAwb0wTJo5MQImOMaR9jImcCzZwiwiqgnsKCFEzhoRpjiI4DpbJRbOl6bffYSE5SqPWMGOGuDMQOAVGXRe15QxGmWXVNSqyigwPefBDYcZbCDM2P4Nw7h-SqgBRPeMiQqrQkXs2fwzyIpRW3vC26aRgxagOfsJIPMQw+WKgQsE7kUixg0QbLRMLxCHXWm1CAFL7GPhiBPPmMYoSopBD5UMspgToqCpCeSARymUNIkK-pzY1hFwBD4dIvgBmTJlARJw-pBzXhfEsrlKyKHrxrmcOOv4NWIF5tqumeqEmGtwc+e+AyQXgn+EmYMqq7UwM7qTZ1fYjwHCqgvO+KFX5RhjDEWGbZnAbG8IkJwIadG1zgWASNkjYZNMCBauwz5PDw1jJrfyClYY2CeZCxaP1Q1cL0Tw+hTt+GFpKfGZJYdoQrHbH7NIx5BnFRcjsPY+sTTcttbmh1idLE9qCrKKEi8FRVR8PIvOoMlFOGZv6DU44shAA */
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
                amount: ({ event }) => event.amount,
                rotate90: ({ event }) => event.rotate90,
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
                nozzles: () => ({}),
                inFeeders: () => ({}),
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
            "assign.component": {
              reenter: true,
              target: "overview",
              actions: assign({
                assigned: ({ context, event }) => ({
                  ...context.assigned,
                  [event.id]: event.placed,
                }),
              }),
            },
            "unassign.component": {
              reenter: true,
              target: "overview",
              actions: assign({
                assigned: ({ context, event }) => {
                  const assigned = { ...context.assigned };
                  delete assigned[event.id];
                  return assigned;
                },
              }),
            },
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

        "compile-program": {
          tags: ["loading"],

          invoke: {
            src: "compileProgram",

            input: ({ context }) => {
              const args: CompileProgramArgs = {
                nozzles: context.nozzles ?? {},
                components: context.assigned ?? {},
                programId: context.definition!.id,
                requestAmount: context.amount ?? 10,
                rotate90: context.rotate90 ?? false,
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

        "load-attached": {
          invoke: [
            {
              src: "loadNozzlesAttached",
              input: ({ context }) => [context.api],
              onDone: {
                actions: assign({
                  nozzles: ({ event }) =>
                    Object.fromEntries(
                      Object.entries(event.output).map(([nozzleId, nozzleDef]) => [
                        +nozzleId,
                        nozzleDef!.id,
                      ]),
                    ),
                }),
              },
            },
            {
              src: "loadFeedersAttached",
              input: ({ context }) => [context.api],
              onDone: {
                target: "overview",
                actions: assign({
                  assigned: ({ context, event }) => {
                    const assigned = { ...context.assigned };
                    for (const [feederId, compDef] of Object.entries(event.output)) {
                      assert(compDef);

                      if (context.definition?.components.find((c) => c.id === compDef.id)) {
                        assigned[compDef.id] = {
                          in: "Feeder",
                          feeder_id: +feederId,
                        };
                      }
                    }

                    return assigned;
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
