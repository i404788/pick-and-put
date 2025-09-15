import { assign, setup } from "xstate";
import type {
  Align,
  CaptureArgs,
  CompDef,
  FeederAction,
  ImageEntry,
  NozzleAction,
  PickupParams,
} from "@/bindings";
import { type Api, getRawWebP, getWebP, unwrap } from "@/lib/api";
import { fromPxToMm } from "@/lib/from-px-to-mm";
import { makeActors } from "@/lib/state-machines/make-actors";
import { type AngledRect, findBoundingRect, ImageWasm } from "@/pnp-lib/pick_and_put_lib";
import { ulid } from "ulid";

function getOffset(
  initial: { x: number; y: number; z: number },
  params: PickupParams,
  feederId: number,
) {
  const reverse = feederId > 33;
  return {
    x: initial.x + (params.offsetX ?? 0) * (reverse ? -1 : 1),
    y: initial.y + (params.offsetY ?? 0) * (reverse ? -1 : 1),
    z: initial.z + (params.offsetZ ?? 0),
  };
}

export default setup({
  types: {
    tags: {} as "loading",
    output: {} as PickupParams,
    input: {} as {
      api: Api;
      compDefId: string;
      type: "tray" | "feeder";
    },
    context: {} as {
      api: Api;
      value: PickupParams;
      compDefId: string;
      type: "tray" | "feeder";

      nozzleId?: number;
      feederId?: number;
      initial?: { x: number; y: number; z: number };

      imageRect?: AngledRect;
      imageRef?: ImageEntry;
      imageUrl?: string;

      captureArgs: CaptureArgs;
    },
  },
  actions: {
    setParams: assign({
      value: ({ context, event }) => ({
        ...context.value!,
        offsetX: event.offsetX ?? context.value?.offsetX,
        offsetY: event.offsetY ?? context.value?.offsetY,
        offsetZ: event.offsetZ ?? context.value?.offsetZ,
      }),
    }),
  },
  actors: makeActors({
    async getInitials(api: Api, feeder: number) {
      const [x, y] = await api.positionOf.query({ Feeder: feeder }).then(unwrap);
      return { x, y, z: -50 };
    },

    async getCompDef(api: Api, compDefId: string) {
      return api.db.compDefs.get.query(compDefId).then(unwrap);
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
      await api.db.feeders.actuate.mutate(feederId, action).then(unwrap);
      await new Promise((r) => setTimeout(r, 333));
    },

    async refreshFeeder(api: Api, feederId: number, nozzleId: number) {
      await api.nozzle.moveTo.mutate({ position: 2000, id: nozzleId }).then(unwrap);
      await api.db.feeders.actuate.mutate(feederId, "Close").then(unwrap);
      await new Promise((r) => setTimeout(r, 333));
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

    async pickupAndCapture(api: Api, captA: CaptureArgs, nozzle: number) {
      await api.nozzle.action.mutate(nozzle, "SuckStart").then(unwrap);
      const imageRef = await api.camera.captureNozzle.query(nozzle, "Front", captA).then(unwrap);
      await api.placedown.mutate(nozzle, { to: "Waste" }).then(unwrap);

      const webp = await getRawWebP(imageRef, api);
      const bytes = new Uint8Array(await webp.arrayBuffer());
      const wasmImage = ImageWasm.fromWebp(bytes);

      const rect = findBoundingRect(wasmImage);
      if (rect) {
        wasmImage.drawAngledRect(rect);
        return {
          imageUrl: URL.createObjectURL(new Blob([wasmImage.toWebp()], { type: "image/webp" })),
          imageRef,
          rect,
        };
      }

      return { imageRef, rect };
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

    async headMove(api: Api, x: number, y: number, align: Align) {
      await api.head.moveToWait.mutate({ x, y, align }).then(unwrap);
    },

    async reset(api: Api, feederId?: number) {
      await api.nozzle.reset.mutate().then(unwrap);
      if (feederId) await api.db.feeders.actuate.mutate(feederId, "Close").then(unwrap);
    },

    async save(api: Api, overwrite: Partial<CompDef> & { id: string }) {
      const entry = Object.assign(
        await api.db.compDefs.get.query(overwrite.id).then(unwrap),
        overwrite,
      );

      await api.db.compDefs.set.mutate(overwrite.id, entry).then(unwrap);
    },
  }),
}).createMachine({
  /** @xstate-layout N4IgpgJg5mDOIC5QDEyTAJwAoEMM4FtYBiWMAFwDoBjHAB3IFcMwBBDKWAbQAYBdRKDoB7WAEtyY4QDtBIAB6IAjDwBMANkoBWAOwAONfr1KALKoA0IAJ7LVAXzuXU6bHkKxKZJnUqQJxaTB5cl4BJBARcUkZOUUEVR4AZm0eVJ4lHR0THnUTHUsbBET1TRM9AE4tY3KdLVUtJXUHJzQITFx8Ik8KRh8-clIKbu9QuUiJKVlwuMyCxA1NJNz1csatPPrmkGc2106PL17KGHIASWkJnAAbEggZMEoxaQA3YQBrB532ty7DnxPzpcbggnq9aNFpKFRuFxhDYohEkpVJQkkpEjlVIk9Ak8nN4g1KJVESYVBVilVElsvnt3MMjgCLpJrrd7o8Xu9Pq1vvs6f8KICmcDQcJwZMuEo+NChKIJjFpog6iZKOo9LV1ElEqt1DoLNYEarKNl1PVEjolI1ypTHNsuTSusIAGYOrwADQAmjR6EwME8oMQ7oE2a8PpRqR1aY7nRR3Z6GMxfSD2aKZFD+GMZXD5QhjEqtJaDCZ1FpUuU8dlkkotMbdGZ1MVjVTbeH7U7XR7aHGfdI-ZgMMIMJQ6FccOQHf2CKGmz8PJG27HvQnhcnIfwpREM5N4Qg0aolIacljMlWsTk8VWdISVuj0bVEnnyo2XM2Z63ox7+oMqLO32vYZuszm2j5jwhbFjwpZ6ggJjlJoKiWkWx7oiSj67M+lDfuQMYfjgEAQOhr6YW6v4bnKoBxIBeYnqBJZnuUyIYg05TZCoiSqCYKHchGBFYRA-gdt6YDEVE-5kYgFHAdR4F4iqegopWZq1tq4EPtaYbTvhUaEb4vEDIEwRCbKUyidutQXoiGiqpqlYVOoeL6Ismq7spSiVGaHF2i+mkxvx8bdsgOBiFckDECw5AYFYBmZsZphVoSOQmCSWiOYkuKQQ0F6FnR0FMXUmL2KpU48hhABan4aV4xWRSJCiIFk5Qovo6SqJU0FVnicHIuUdGsSeGTFFaLRPupJXoXQYDSNS-qssKIZqUVBHFaN43UomYIjmKq5pjCJFGTVCDqCoypVkiWTGvUKrtSsPCUC5SV6D1KiNO5aEjQQwjPGAAASYA4VNgYzZyQ3zZpi1vR9304atIrrSmm1hNKwmkXt5oJSixp3uZ-WVu1Ojqoau50TwYFKPdOjPcNC2UFcwgAO6YAAcsIABeTNBX9DwA5OQNcSDVO0wzzOs2AUPLqm8Proju1xOaSWUNiOjlBUOhqCruqFKY9TKi1mIkqqlR6OTwMVYOYjUG8vSsNIEAAMJeswYDs0GHJc6hFO83Qpvm3Qls23bLAizDK6SltCOGVuB3XUWB2qKdqjnXo7X3ZHZQmLouOWg07EFdzLbu57FtW7bnYOwGHPsrNhU88bHtmwXvvFwHEJQhK6aS+HPAXru6xFoWximokONYjdRLlDk6rFBohtVxQi0117PtFwJxC9v2g7DqO44u5xufV-n3uF37wtLoHYut2HWYR0d0ex-H7U1Eqj26AYPB6Hk2pTzvM-af4YOCSHEvn2MnHa6XVQGGCYmiPQWh2rrCVDlMwZpEgpRWEoD+nljYfh8iwKqSM4jAMJKA0eMcIFYmgZBFyqdCQNCqMrECCRUHZ1dkbL+H4HRPDELAAAFjgqW8wEgELAcQkkpD2qqGMIaVOtZmqsS6gbRh290EsJ0iFMADoWBcMoA6W0PCtyVAEV1BomplZXkTjoZIo9KyVBVC5ZqWdBpMOnuQRaWDfT+UCsFUK4UdEAWLCiDONRsQlBJEoO+mJlTpHVFeMwWIGH2IUeVL+6iKCO05nNRxi0knkEbhtYO4s-y4OUOseqcEX5x2MZaAe5CxGdVToedUGQ3LyI8gkpxNBqZkEmqXJ2Fcc6KNadQdpYAVrHybnDM+UU9o8DxDwNBmj2FcMgJ4HAzxfQpPLoDBxXQ2EXAWXhWAyzFxJhPmM7abcswkwMH4lKloFZVhAvkch6JkQrC0EUompoiwOGtNIYQbR4DhDSUQcZ1U4gAFoYJ4lBRkOBhDM4K2grEm0vTeTAoKfECC6tciGiSqYO8lYrJiNmX8b+5BUW8IQIrSg9Q0g1jMfUaCeJ6yEgqFUFytR6hPSaWhYlDIgT-NDhMvBlLqHamyKZOoSRGXQTisaaCcc6xJEyLMjC7oyXhzyEBGJJhTQ5FxmrBElYr71EVnUKyJRlXcXbH7X0arzlE3qinaJTV7pILPB3OWUCmIlGLKPfQdikWbL6TxCQtrjIvM1TmHV2pjRlmKCiaCZRmrYkLAkLQFqvJWs7K4gKQUIChuRq8uBSV6iqhji5GoZ4NAojqHmXcSDdCWnTRVfNYKyiQoNGBHINQ7w+s+Vyt2xthBjQmraFt8wahyzUHWvMVZdwmEulAtG6QQJMRfnkf1gK+mg3el9H6ebTmAL2kxWSpgQKVnSIWe1g8tCEgJi-VYJNdVNq-tTOmGBGYsyCmO7ciILyVBjgYLIqQqzzvIYqCR6wMh6GMA0Se-bmGtLnnXRe9tv1IPqorbV3cVC5GMKEzq1DdCYnls+1p-Rv3mn1duCpcVLFVmqLY0jzjrV+RzZAb9x6brZEShe9UeY77am0CTDQuMzFFgVkxygmS0PiLxblaDB0mKVPViWiD2raivMRHIuJzSRoDNEEM0dB6JnkCHcocelBkGjygUTUyDygoOlJftXQQFmo2L0OqOiuoABGwhyCmYIOZgkVmX7Fl0GnSwPooCcKc5kC8tbVh0Q8+BOOlgaZiAgOQThtgpkgE4WAMQ0WnNtr2uJ1ziWxGedS+QizIWbPhaVfB2k2yOH5f3QKkF5mdRySSv1KdagyHqxcpHFqisPPIO1bMlruylkrO7BRnU110i9YVcA+ooj9DDyKbkU02roNTfmW12b7HjOdfiOkE95YgnFhOu1dE10EqvJjtqJKZQrQOCAA */
  id: "FeederParams",

  initial: "setup",

  context: ({ input }) => ({
    api: input.api,
    type: input.type,
    compDefId: input.compDefId,

    value: {
      id: ulid(),
      offsetX: 0,
      offsetY: 0,
      offsetZ: 0,
    },

    captureArgs: {
      side: "Left",
      brightness_prec: 0.5,
      flash_inner: true,
      flash_middle: false,
      flash_outer: true,
    },
  }),

  states: {
    setup: {
      states: {
        edit: {
          on: {
            next: "getInitials",

            "set.setup": {
              target: "edit",

              actions: assign({
                feederId: ({ context, event }) => event.feederId ?? context.feederId,
                nozzleId: ({ context, event }) => event.nozzleId ?? context.nozzleId,
              }),
            },
          },
        },

        getInitials: {
          invoke: [
            {
              src: "getInitials",
              input: ({ context }) => [context.api, context.feederId!],
              onDone: {
                actions: assign({ initial: ({ event }) => event.output }),
              },
            },
            {
              src: "getCompDef",
              input: ({ context }) => [context.api, context.compDefId],
              onDone: {
                actions: assign({
                  value: ({ context, event }) =>
                    (context.type === "feeder"
                      ? event.output.feederParams
                      : event.output.trayParams) ?? context.value,
                }),
              },
            },
            {
              src: "reset",
              input: ({ context }) => [context.api, context.feederId],
              onDone: "#FeederParams.offsetXY",
            },
          ],
        },
      },

      initial: "edit",
    },

    offsetXY: {
      states: {
        capturing: {
          invoke: {
            src: "moveCaptureFeeder",
            input: ({ context }) => {
              const coords = getOffset(context.initial!, context.value, context.feederId!);
              return [context.api, context.captureArgs, context.feederId!, coords.x, coords.y];
            },
            onDone: {
              target: "edit",
              actions: assign({
                imageRef: ({ event }) => event.output,
              }),
            },
            onError: "capturingFailed",
          },
        },

        edit: {
          on: {
            "set.offsetXY": {
              reenter: true,
              target: "capturing",
              actions: [{ type: "setParams" }],
            },

            "add.offsetXY": {
              target: "capturing",
              actions: assign({
                value: ({ context, event }) => ({
                  ...context.value!,
                  offsetX: context.value!.offsetX + (event.offsetX ?? 0),
                  offsetY: context.value!.offsetY + (event.offsetY ?? 0),
                }),
              }),
            },

            capture: "capturing",
            next: {
              target: "#FeederParams.offsetZ",
              actions: assign({
                imageRef: () => undefined,
              }),
            },
          },
        },

        capturingFailed: {
          on: {
            retry: "capturing",
          },
        },
      },

      initial: "capturing",
    },

    offsetZ: {
      states: {
        openFeeder: {
          invoke: {
            src: "feederAction",
            onDone: "moveHead",
            input: ({ context }) => [context.api, context.feederId!, "Open"],
          },
        },

        moveHead: {
          invoke: {
            src: "headMove",
            onDone: "lowerNozzle",
            input: ({ context }) => {
              const coords = getOffset(context.initial!, context.value, context.feederId!);
              return [context.api, coords.x, coords.y, { Nozzle: context.nozzleId! }];
            },
          },
        },

        lowerNozzle: {
          invoke: {
            src: "nozzleTo",
            onDone: "edit",
            input: ({ context }) => [
              context.api,
              context.nozzleId!,
              getOffset(context.initial!, context.value, context.feederId!).z,
            ],
          },
        },

        pickupAndCapture: {
          invoke: {
            src: "pickupAndCapture",
            input: ({ context }) => [context.api, context.captureArgs, context.nozzleId!],

            onDone: [
              {
                target: "moveHead",
                guard: ({ event }) => !!event.output.rect,
                actions: assign({
                  imageRect: ({ event }) => event.output.rect!,
                  imageUrl: ({ event }) => event.output.imageUrl!,
                  imageRef: ({ event }) => event.output.imageRef,
                }),
              },
              {
                target: "moveHead",
                actions: assign({
                  imageRect: () => undefined,
                  imageUrl: () => undefined,
                  imageRef: ({ event }) => event.output.imageRef,
                }),
              },
            ],

            onError: "capturingFailed",
          },
        },

        edit: {
          on: {
            move: "lowerNozzle",
            capture: "pickupAndCapture",
            "refresh.feeder": "refreshFeeder",
            finish: "reset",
          },
        },

        capturingFailed: {
          on: {
            retry: "pickupAndCapture",
          },
        },

        reset: {
          invoke: {
            src: "reset",
            onDone: {
              target: "#FeederParams.finished",
              reenter: true,
            },
            input: ({ context }) => [context.api, context.feederId],
          },
        },

        refreshFeeder: {
          invoke: {
            src: "refreshFeeder",
            onDone: "openFeeder",
            input: ({ context }) => [context.api, context.feederId!, context.nozzleId!],
          },
        },

        closeFeeder: {
          invoke: {
            src: "feederAction",
            onDone: "moveHead",
            input: ({ context }) => [context.api, context.feederId!, "Close"],
          },
        },
      },

      initial: "openFeeder",

      on: {
        "set.offsetZ": {
          actions: assign({
            value: ({ context, event }) => ({
              ...context.value!,
              offsetZ: event.offsetZ ?? context.value?.offsetZ,
            }),
          }),
        },
      },
    },

    finished: {
      initial: "saving",
      states: {
        saving: {
          invoke: {
            src: "save",
            onDone: "saved",
            input: ({ context }) => {
              const entry: Partial<CompDef> & { id: string } = {
                id: context.compDefId,
                image: context.imageRef!.id,
                sizeX: fromPxToMm(context.imageRect!.width, "Back"),
                sizeY: fromPxToMm(context.imageRect!.height, "Back"),
              };

              if (context.type === "feeder") {
                entry.feederParams = { ...context.value, confirmed: false };
              } else {
                entry.trayParams = { ...context.value, confirmed: false };
              }

              return [context.api, entry];
            },
          },
        },

        saved: {
          type: "final",
        },
      },
    },
  },

  on: {
    "set.captureArgs": {
      actions: assign({
        captureArgs: ({ event }) => event.args,
      }),
    },
  },
});
