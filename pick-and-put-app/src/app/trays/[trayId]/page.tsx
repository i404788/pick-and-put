"use client";
import { Button, Card, Empty, Input, InputNumber, Select, Space, Spin } from "antd";
import build from "next/dist/build";
import { useParams } from "next/navigation";
import { useContext, useEffect, useState } from "react";
import { Group, Rect, Text } from "react-konva";
import { ImageEntry, Tray } from "@/bindings";
import {
  CaptureArgsController,
  DEFAULT_CAPTURE_ARGS,
  useCaptureArgs,
} from "@/components/capture-args";
import { ImageEntryComp, ImageEntryCrossed } from "@/components/image-ref-image";
import { SimpleInput, SimpleInputNumber, SimpleWrap } from "@/components/input";
import { ApiContext } from "@/components/layouts/context-provider";
import { Minimap } from "@/components/minimap/minimap";
import { MINIMAP_CONSTS, MinimapApi, UseMinimapApi } from "@/components/minimap/use-minimap";
import { Api, unwrap, useFn } from "@/lib/api";
import { assert } from "@/lib/assert";
import { repeat, repeat0 } from "@/lib/nozzles";
import { usePartialState } from "@/lib/use-partial-state";

interface Props {
  api: Api;
  tray: Tray;
  minimap: MinimapApi;
  $tray: (value: Partial<Tray>) => void;
  xy: [number, number];
  $xy: (xy: [number, number]) => void;
}

export default function Page() {
  const api = useContext(ApiContext);
  const trayId = useParams().trayId as string;
  const minimap = UseMinimapApi();

  const [xy, $xy] = useState<[number, number]>([0, 450]);
  const { value: tray, update: $tray } = usePartialState<Tray>();

  useEffect(() => void api.db.trays.get.query(trayId).then(unwrap).then($tray), []);

  const { run: submit, running: submitting } = useFn(async () => {
    assert(tray);
    await api.db.trays.set.mutate(trayId, tray).then(unwrap);
  });

  if (!tray) {
    return <Spin />;
  }

  return (
    <div className="max-w-3xl mx-auto grid gap-4">
      <General
        api={api}
        tray={tray}
        $tray={$tray}
        xy={xy}
        $xy={$xy}
        minimap={minimap}
      />

      <Validate
        api={api}
        tray={tray}
        $tray={$tray}
        xy={xy}
        $xy={$xy}
        minimap={minimap}
      />

      <Card
        size="small"
        className="flex justify-end"
      >
        <Button
          type="primary"
          loading={submitting}
          onClick={submit}
        >
          Submit
        </Button>
      </Card>
    </div>
  );
}

function General({ api, tray, $tray, xy, minimap }: Props) {
  const [captureAsFullId, $captureAsFullId] = useState<number>();

  const { run: captureAsFull, running: capturingAsFull } = useFn(
    async (is: "full" | "empty", slotId: number) => {
      const slotY = Math.floor(slotId / tray.slotCountX);
      const slotX = slotId % tray.slotCountX;

      const x = xy[0] + slotX * tray.slotDeltaX;
      const y = xy[1] - slotY * tray.slotDeltaY;

      const image = await minimap.captureTarget({
        xMm: x,
        yMm: y,
        width: tray.slotDeltaX,
        height: tray.slotDeltaY,
      });

      if (is === "full") {
        $tray({ slotFilledImage: image.id });
      } else {
        $tray({ slotEmptyImage: image.id });
      }
    },
  );

  return (
    <Card>
      <div className="grid gap-2 grid-cols-2">
        <SimpleInput
          className="col-span-2"
          label="Name"
          value={tray.name}
          onValue={(name) => $tray({ name })}
        />
        <SimpleInputNumber
          className="w-32!"
          min={1}
          suffix="x"
          label="Amount slots X-axis"
          value={tray.slotCountX}
          onValue={(slotCountX) => $tray({ slotCountX })}
        />
        <SimpleInputNumber
          className="w-32!"
          min={1}
          suffix="x"
          label="Amount slots Y-axis"
          value={tray.slotCountY}
          onValue={(slotCountY) => $tray({ slotCountY })}
        />
        <SimpleInputNumber
          className="w-32!"
          min={0}
          suffix="mm"
          label="Delta X-axis"
          value={tray.slotDeltaX}
          onValue={(slotDeltaX) => $tray({ slotDeltaX })}
        />
        <SimpleInputNumber
          className="w-32!"
          min={0}
          suffix="mm"
          label="Delta Y-axis"
          value={tray.slotDeltaY}
          onValue={(slotDeltaY) => $tray({ slotDeltaY })}
        />
        <SimpleInputNumber
          className="w-32!"
          min={0}
          suffix="mm"
          label="Estimated size X"
          value={tray.slotCountX * tray.slotDeltaX}
          readOnly
        />
        <SimpleInputNumber
          className="w-32!"
          min={0}
          suffix="mm"
          label="Estimated size X"
          value={tray.slotCountY * tray.slotDeltaY}
          readOnly
        />

        <SimpleWrap label="Filled slot image">
          <div className="w-48 aspect-square">
            {tray.slotFilledImage ? (
              <ImageEntryComp entryId={tray.slotFilledImage} />
            ) : (
              <Empty description="None created yet" />
            )}
          </div>
        </SimpleWrap>

        <SimpleWrap label="Filled slot image">
          <div className="w-48 aspect-square">
            {tray.slotEmptyImage ? (
              <ImageEntryComp entryId={tray.slotEmptyImage} />
            ) : (
              <Empty description="None created yet" />
            )}
          </div>
        </SimpleWrap>

        <Space.Compact>
          <Select
            showSearch
            className="grow"
            onSelect={$captureAsFullId}
            options={repeat0(tray.slotCountX * tray.slotCountY).map((id) => ({
              label: `Capture ${id.toString().padStart(2, "0")}`,
              value: id,
            }))}
            placeholder="Capture slot"
          />

          <Button
            type="primary"
            disabled={!captureAsFullId}
            variant={tray.slotFilledImage ? "outlined" : "solid"}
            color={tray.slotFilledImage ? undefined : "primary"}
            loading={capturingAsFull}
            onClick={() => captureAsFull("full", captureAsFullId!)}
          >
            as full
          </Button>
          <Button
            type="primary"
            disabled={!captureAsFullId}
            variant={tray.slotEmptyImage ? "outlined" : "solid"}
            color={tray.slotEmptyImage ? undefined : "primary"}
            loading={capturingAsFull}
            onClick={() => captureAsFull("empty", captureAsFullId!)}
          >
            as empty
          </Button>
        </Space.Compact>
      </div>
    </Card>
  );
}

function Validate({ tray, xy, $xy, minimap }: Props) {
  return (
    <Minimap
      minimap={minimap}
      objects={[
        {
          key: "tray",
          xMm: xy[0],
          yMm: xy[1],
          width: tray.slotCountX * tray.slotDeltaX,
          height: tray.slotCountY * tray.slotDeltaY,

          move: (x, y) => $xy([x, y]),
          build: () => (
            <>
              {repeat0(tray.slotCountY).map((y) =>
                repeat0(tray.slotCountX).map((x) => (
                  <Group
                    key={`${x};${y}`}
                    x={x * tray.slotDeltaX}
                    y={y * tray.slotDeltaY}
                  >
                    <Rect
                      width={tray.slotDeltaX}
                      height={tray.slotDeltaY}
                      stroke={"#1677ff"}
                      strokeWidth={0.5}
                    />

                    <Text
                      x={tray.slotDeltaX / 2 - 4.5}
                      y={tray.slotDeltaY / 2 - 5}
                      fill={"#1677ff"}
                      fontSize={8}
                      text={`${y * tray.slotCountX + x}`.padStart(2, "0")}
                    />
                  </Group>
                )),
              )}
            </>
          ),
        },
      ]}
    />
  );
}
