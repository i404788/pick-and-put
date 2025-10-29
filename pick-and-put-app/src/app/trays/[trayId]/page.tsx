"use client";
import { Button, Card, Input, InputNumber, Spin } from "antd";
import { useParams } from "next/navigation";
import { useContext, useEffect, useState } from "react";
import { ImageEntry, Tray } from "@/bindings";
import { CaptureArgsController, useCaptureArgs } from "@/components/capture-args";
import { ImageEntryComp, ImageEntryCrossed } from "@/components/image-ref-image";
import { SimpleInput, SimpleInputNumber } from "@/components/input";
import { ApiContext } from "@/components/layouts/context-provider";
import { Api, unwrap, useFn } from "@/lib/api";
import { assert } from "@/lib/assert";
import { usePartialState } from "@/lib/use-partial-state";

interface Props {
  api: Api;
  tray: Tray;
  $tray: (value: Partial<Tray>) => void;
}

export default function Tray() {
  const api = useContext(ApiContext);
  const trayId = useParams().trayId as string;

  const [xy, $xy] = useState([100, 450]);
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
      />
      <Validate
        api={api}
        tray={tray}
        $tray={$tray}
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

function General({ api, tray, $tray }: Props) {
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
      </div>
    </Card>
  );
}

function Validate({ api, tray, $tray }: Props) {
  const [x, $x] = useState(300);
  const [y, $y] = useState(300);
  const [cArgs, $cArgs] = useCaptureArgs();
  const [image, $image] = useState<ImageEntry>();
  const [capturedFrame, $capturedFrame] = useState(false);

  const { run: captureFrame, running: capturingFrame } = useFn(async (x: number, y: number) => {
    $image(undefined);
    $capturedFrame(true);
    await api.camera.captureXY.query({ x, y, align: "Center" }, cArgs).then(unwrap).then($image);
  });

  const { run: captureOne, running: capturingOne } = useFn(async () => {
    $image(undefined);
    $capturedFrame(false);
    const xhalf = tray.slotDeltaX * 0.5;
    const yhalf = tray.slotDeltaY * 0.5;

    const xy1: [number, number] = [x - xhalf, y - yhalf];
    const xy2: [number, number] = [x + xhalf, y + yhalf];

    await api.camera.captureBig.query(xy1, xy2, cArgs).then(unwrap).then($image);
  });

  const { run: captureRow, running: capturingRow } = useFn(async () => {
    $image(undefined);
    $capturedFrame(false);
    const { slotDeltaX, slotDeltaY, slotCountY } = tray;
    const xhalf = slotDeltaX * 0.5;
    const yhalf = slotDeltaY * 0.5;

    const xy1: [number, number] = [x - xhalf, y - yhalf];
    const xy2: [number, number] = [x + xhalf, y + yhalf + slotDeltaY * slotCountY];

    await api.camera.captureBig.query(xy1, xy2, cArgs).then(unwrap).then($image);
  });

  return (
    <Card>
      <div className="grid gap-2 grid-cols-2">
        <SimpleInputNumber
          className="w-32!"
          min={1}
          suffix="mm"
          precision={2}
          label="X"
          value={x}
          onValue={$x}
        />
        <SimpleInputNumber
          className="w-32!"
          min={1}
          suffix="mm"
          precision={2}
          label="y"
          value={y}
          onValue={$y}
        />

        <div className="col-span-2">
          <CaptureArgsController
            args={cArgs}
            onChange={$cArgs}
          />
        </div>

        <div className="col-span-2 flex justify-end gap-2">
          <Button
            onClick={() => captureFrame(x, y)}
            loading={capturingFrame}
            variant="solid"
          >
            Capture frame
          </Button>
          <Button
            onClick={captureOne}
            loading={capturingOne}
            variant="solid"
          >
            Capture slot
          </Button>
          <Button
            onClick={captureRow}
            loading={capturingRow}
            variant="solid"
            color="danger"
          >
            Capture row
          </Button>
        </div>

        <div className="col-span-2 aspect-square">
          {capturedFrame ? (
            <ImageEntryCrossed
              entryId={image?.id}
              onClick={(xDelta, yDelta) => {
                $x(x + xDelta);
                $y(y + yDelta);
                captureFrame(x + xDelta, y + yDelta);
              }}
            />
          ) : (
            <ImageEntryComp entryId={image?.id} />
          )}
        </div>
      </div>
    </Card>
  );
}
