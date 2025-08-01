import { assign, setup } from "xstate";
import type { CaptureArgs, ImageRef, Tray } from "@/bindings";
import { type Api, unwrap } from "@/lib/api";
import { makeActors } from "@/lib/state-machines/make-actors";

export default setup({
  types: {
    input: {} as {
      api: Api;
      trayId?: string;
    },

    context: {} as {
      api: Api;
      tray: Tray;
      saved: boolean;
      trayId?: string;
      count: number;
      imageRef?: ImageRef;
      cArgs: CaptureArgs;
      position: {
        x: number;
        y: number;
      };
    },
  },

  actions: {
    setTray: assign({
      saved: false,
      tray: ({ context, event }) => {
        return {
          ...context.tray,
          name: event.name ?? context.tray.name,
          slotDeltaX: event.slotDeltaX ?? context.tray.slotDeltaX,
          slotDeltaY: event.slotDeltaY ?? context.tray.slotDeltaY,
          slotCountX: event.slotCountX ?? context.tray.slotCountX,
          slotCountY: event.slotCountY ?? context.tray.slotCountY,
          offsetZ: event.offsetZ ?? context.tray.offsetZ,
        };
      },
    }),
    setPos: assign({
      position: ({ context, event }) => {
        return {
          ...context.position,
          x: event.x ?? context.position.x,
          y: event.y ?? context.position.y,
        };
      },
    }),
  },

  actors: makeActors({
    async save(api: Api, tray: Tray) {
      return api.db_tray_put.mutate(tray).then(unwrap);
    },
    async load(api: Api, trayId?: string) {
      return trayId ? api.db_tray_get.query(trayId).then(unwrap) : null;
    },
    async headToAndCapture(api: Api, x: number, y: number, cArgs: CaptureArgs) {
      await api.head_move_to_wait.mutate({ align: "CamLeft", x, y }).then(unwrap);
      return api.camera_capture.query("Left", cArgs).then(unwrap);
    },
  }),
}).createMachine({
  /** @xstate-layout N4IgpgJg5mDOIC5QGMCGAbAlgIwE6oBcwAVfATwGJkBBXKWAbQAYBdRUABwHtZMDMuAO3YgAHoiYAaEGQkBfOdLRY8hEuQB06LqgiZBUChCFgN+gG5cA1qeU58RUqjJadegwgtc0-Icxb+Ity8vsJIYogAtADMABwasQBsACwAnMmxsUwA7NHZAEyJ0dKyCNlM+Rr5AKz5eUnZ1UWxqQpKGPZqTi6CqAC2+oawYASB4cF8AmGg4gj1CUzRddFpTLHZqamJJYixydVVdbXV0dVMqUyJsW0gdqqOmr0DBlQd92BjnDyTQiKzidlEho1vl1i1YvkAIyg7I7BCQyF7DSpKGJfLJc6paKQtE3O4OdTODRPQYUWCocwfVhBb6hP6ISGpSEaJbJfI5FrVSEVWLFGQMy7ZDRcwqZarrarJOJ4t4E7oacnmUnGQSmLw2DT4rqaRWDTyCSw+Kb+T4gCZ08KzfIXDSA1ISlbRRJMHLVOHcxKpYHQq4bc6Sk4ylRyzQQMDoAioCjYVDIKym81TellVIHTbVbKIlGJRLc-LuxHJZGo9GY7GJIOdB5EsMR1AaPpcPQAMzIpMblITtKTlt2ySBTEZvKZhUhUshcIx8Wd7OicXy5WSlfe8trkYbTcwrdJwwIAGEuABXQSjanjbu-XsILbTse56onXlpZJwvJFoqSiHJcpbM7RZchjW4bro2LZti8u4AAo8F2IQ9jMDJQpU6xsoO6KZlcr7ZO+pwnNUFygnkrSKLcsrakBdYbmBO4jLBPzTBE8LnEKeSQtE5z7OxaSwvyczYRoH4ZOh5yJFyAHkS4a71h2YDUIIEB7qgHAEIeuBgEYJhmAa1i2GR1aScB0lcJSckKUpKlqfqhqEMarB0RaCEIDmTAsvsTBnBC6QXC+vEZvE7notiY77Ok2TifpGhSRuJnyYpymqepYC4LgXC4BoHDoIQzapX0mp6YSBmUTJplxRZYBWd4Nl+HZZ5fHBl6OSc765C6Jz3k6E68c+wp-rkgItOikLhQVkWGXl8W4IMABiqCYOgkAUGpBC4GQ9nwYx6RApCD5nNhGRSpKcLOkKmZnA+2SArmqbDauY1oBN02zfNEDRrG8a1WaF4MbMZ1VNEmz7AibWLD5pQFNOjQXXOqaMgiCgkYITZwCIWr6TS9XfVESQJCk6SZDkeSFHypQIkW2GbKmsRNFkY7XCRqMjdouiDOj9HJoilQAoimSEwuolwuylTops2R7EwGK4WF9P5fKJIGKzDmMTCGgYvalypliBROnCWxAhm+GpBdhSXOsN06hSLPnhjyZQsyoLcvtOKQrkKIFrmKuogi6KiY0ZsUZGCvrbMGRAgC7HuR1wM8aUSEaGxrr-dCqw5n7hUgZu27y1bbNXns0Qq8kY5rCshF1JOWLAn+6yiWOXLEe0wYSaNRXGbJsXmQlgcNYxVxehklxHP2LRjgLmwCexuQpPhBTfku0uNxFUX3RZj1zZAXeYwgsQInHUJEWkSwLtHiAFHb0KIgC37iyk8NyEAA */
  id: "calibrateTray",
  initial: "loading",

  context: ({ input }) => ({
    api: input.api,
    trayId: input.trayId,
    cArgs: {
      side: "Left",
      brightness_prec: 0.3,
      flash_inner: true,
      flash_middle: true,
      flash_outer: true,
    },

    count: 1,
    position: {
      x: 300,
      y: 400,
    },
    tray: {
      id: self.crypto.randomUUID(),
      name: "",

      slotDeltaX: 0,
      slotDeltaY: 0,

      slotCountX: 0,
      slotCountY: 0,

      offsetZ: undefined,
    },
  }),

  on: {
    cArgs: {
      actions: assign({
        cArgs: ({ event }) => event.cArgs,
      }),
    },
  },

  states: {
    loading: {
      invoke: {
        src: "load",
        input: ({ context }) => [context.api, context.trayId],
        onDone: {
          target: "naming",
          actions: assign({
            tray: ({ context, event }) => event.output ?? context.tray,
          }),
        },
      },
    },

    naming: {
      on: {
        set: { actions: "setTray" },
        calibrate: "delta",

        save: {
          target: "saving",
          reenter: true,
          guard: ({ context: { tray } }) =>
            tray.name !== "" && (tray.slotCountX > 0 || tray.slotCountY > 0),
        },
      },
    },

    saving: {
      invoke: {
        src: "save",
        input: ({ context }) => [context.api, context.tray],
        onDone: "naming",
      },
    },

    delta: {
      states: {
        modifying: {
          on: {
            move: "moveAndCapture",
            setCount: {
              actions: assign({
                count: ({ event }) => event.count,
              }),
            },
            setPos: {
              actions: "setPos",
            },
            set: {
              actions: "setTray",
            },
          },
        },

        moveAndCapture: {
          invoke: {
            src: "headToAndCapture",
            input: ({ context }) => {
              const count = context.count - 1; // Adjust for zero-based index
              const { slotCountX, slotCountY, slotDeltaX, slotDeltaY } = context.tray;
              const slotX = count % (slotCountX * slotCountY);
              const slotY = Math.floor(slotX / slotCountX);

              const x = context.position.x + slotX * slotDeltaX;
              const y = context.position.y + slotY * slotDeltaY;
              return [context.api, x, y, context.cArgs];
            },
            onDone: {
              target: "modifying",
              actions: assign({
                imageRef: ({ event }) => event.output,
              }),
            },
            onError: "capturingFailed",
          },
        },

        capturingFailed: {
          on: {
            retry: "moveAndCapture",
            back: "#calibrateTray.naming",
          },
        },
      },

      initial: "moveAndCapture",

      on: {
        back: "naming",
      },
    },
  },
});
