"use client";

import {
  ArrowLeftOutlined,
  ColumnHeightOutlined,
  ControlOutlined,
  DeleteFilled,
  NumberOutlined,
  ReloadOutlined,
  ToolOutlined,
} from "@ant-design/icons";
import { useMachine } from "@xstate/react";
import {
  Button,
  Card,
  Checkbox,
  Descriptions,
  Empty,
  Image,
  Input,
  InputNumber,
  Select,
} from "antd";
import { useParams } from "next/navigation";
import { useContext, useMemo } from "react";
import type { AnyEventObject, StateFrom } from "xstate";
import { CameraSidebar } from "@/components/camera-sidebar";
import { ApiContext } from "@/components/layouts/context-provider";
import { useWebP } from "@/lib/api";
import { decimal } from "@/lib/decimal";
import createTraySm, { getTraySlotPos } from "./calibrate-tray.sm";

interface TrayPageMachine {
  $: StateFrom<typeof createTraySm>;
  send: (event: AnyEventObject) => void;
}

export default function CreateTrayPage() {
  const api = useContext(ApiContext);
  const trayId = useParams().trayId as string;
  const [$, send] = useMachine(createTraySm, {
    input: {
      trayId: trayId !== "new" ? trayId : undefined,
      api,
    },
  });

  if ($.matches("calibratingXY")) {
    return <CalibratingXYScreen $={$} send={send} />;
  }

  if ($.matches("calibratingZ")) {
    return <CalibratingZScreen $={$} send={send} />;
  }

  if ($.matches("testing")) {
    return <TestingScreen $={$} send={send} />;
  }

  return (
    <Card className="max-w-xl">
      <Descriptions
        title="Create Tray"
        column={2}
        items={[
          {
            label: "Name",
            children: (
              <Input
                size="small"
                value={$.context.tray.name}
                onChange={(e) => send({ type: "set.tray", name: e.target.value })}
              />
            ),
            span: "filled",
          },
          {
            label: "Slot count X",
            children: (
              <InputNumber
                size="small"
                value={$.context.tray.slotCountX}
                onChange={(value) => send({ type: "set.tray", slotCountX: value })}
              />
            ),
          },
          {
            label: "Slot count Y",
            children: (
              <InputNumber
                size="small"
                value={$.context.tray.slotCountY}
                onChange={(value) => send({ type: "set.tray", slotCountY: value })}
              />
            ),
          },
          {
            label: "Slot delta X",
            children: $.context.tray.slotDeltaX,
          },
          {
            label: "Slot delta Y",
            children: $.context.tray.slotDeltaY,
          },
        ]}
      />

      <div className="mt-4 flex items-center gap-2">
        <Button
          loading={$.matches("saving")}
          type={$.can({ type: "save" }) ? "primary" : "default"}
          disabled={!$.can({ type: "save" }) || $.context.saved}
          onClick={() => send({ type: "save" })}
        >
          Save
        </Button>

        <div className="flex-1"></div>

        <Button
          type={$.can({ type: "save" }) ? "default" : "primary"}
          onClick={() => send({ type: "calibrateZ" })}
          disabled={!$.can({ type: "calibrateZ" })}
          icon={<ColumnHeightOutlined />}
        >
          Calibrate Z
        </Button>

        <Button
          type={$.can({ type: "save" }) ? "default" : "primary"}
          onClick={() => send({ type: "calibrateXY" })}
          disabled={!$.can({ type: "calibrateXY" })}
          icon={<NumberOutlined />}
        >
          Calibrate XY
        </Button>
        <Button
          onClick={() => send({ type: "test" })}
          disabled={!$.can({ type: "test" })}
          icon={<ToolOutlined />}
        >
          Test
        </Button>
      </div>
    </Card>
  );
}

function CalibratingZScreen({ $, send }: TrayPageMachine) {
  return (
    <Card className="max-w-xl">
      <Descriptions
        title="Create Tray"
        items={[
          {
            label: "offset Z",
            children: (
              <InputNumber
                size="small"
                step={10}
                value={$.context.tray.offsetZ}
                onChange={(value) => send({ type: "set.tray", offsetZ: value })}
              />
            ),
          },
        ]}
      />

      <div className="mt-4 flex items-center gap-2">
        <Button
          loading={$.matches("saving")}
          type={$.can({ type: "save" }) ? "primary" : "default"}
          disabled={!$.can({ type: "save" }) || $.context.saved}
          onClick={() => send({ type: "save" })}
        >
          Save
        </Button>

        <div className="flex-1"></div>

        <Button
          type="link"
          onClick={() => send({ type: "back" })}
          disabled={!$.can({ type: "back" })}
          icon={<ArrowLeftOutlined />}
        >
          Return
        </Button>
      </div>
    </Card>
  );
}

function TestingScreen({ $, send }: TrayPageMachine) {
  const api = $.context.api;
  const ctx = $.context;
  const tray = ctx.tray;
  const { src } = useWebP(api, ctx.imageRef);

  const maxCount = tray.slotCountX * tray.slotCountY - 1;

  return (
    <div className="grid grid-cols-[auto_1fr] gap-4 content-start">
      <div>
        <CameraSidebar
          src={src}
          error={$.context.error}
          retry={() => send({ type: "retry" })}
          retryDisabled={!$.can({ type: "retry" })}
          className="w-[300px]"
          args={$.context.cArgs}
          onArgs={(cArgs) => send({ type: "cArgs", cArgs })}
        />
      </div>

      <div className="flex flex-col gap-4">
        <Card title="Parameters" size="small" className="max-w-xl">
          <Descriptions
            items={[
              {
                label: "Nozzle",
                children: (
                  <Select
                    style={{ width: 300 }}
                    size="small"
                    value={$.context.testing.nozzleId}
                    onChange={(value) => send({ type: "set.testing", nozzleId: value })}
                    disabled={!$.can({ type: "set.testing" })}
                    options={[...Array(8).keys()].map((i) => ({
                      label: `Nozzle ${i + 1}`,
                      value: i + 1,
                    }))}
                  />
                ),
              },
              {
                label: "From",
                children: (
                  <InputNumber
                    style={{ width: 300 }}
                    size="small"
                    min={0}
                    max={maxCount}
                    suffix={`/${maxCount}`}
                    value={$.context.testing.pickupNr}
                    onChange={(value) => send({ type: "set.testing", pickupNr: value })}
                    disabled={!$.can({ type: "set.testing" })}
                  />
                ),
              },
              {
                label: "To",
                children: (
                  <InputNumber
                    style={{ width: 300 }}
                    size="small"
                    min={0}
                    max={maxCount}
                    suffix={`/${maxCount}`}
                    value={$.context.testing.placedownNr}
                    onChange={(value) => send({ type: "set.testing", placedownNr: value })}
                    disabled={!$.can({ type: "set.testing" })}
                  />
                ),
              },
            ]}
          />

          {JSON.stringify($.value, null, 2)}

          <div className="mt-4 flex gap-2">
            <Button
              type="link"
              onClick={() => send({ type: "back" })}
              disabled={!$.can({ type: "back" })}
              icon={<ArrowLeftOutlined />}
            >
              Return
            </Button>

            <div className="flex-1"></div>

            <Button
              type="primary"
              onClick={() => send({ type: "pickUp" })}
              disabled={!$.can({ type: "pickUp" })}
            >
              Pick up
            </Button>
            <Button
              type="primary"
              onClick={() => send({ type: "placeDown" })}
              disabled={!$.can({ type: "placeDown" })}
            >
              Place down
            </Button>
            <Button
              color="danger"
              variant="solid"
              onClick={() => send({ type: "drop" })}
              disabled={!$.can({ type: "drop" })}
            >
              Drop
            </Button>
            <Button
              color="danger"
              variant="solid"
              onClick={() => send({ type: "waste" })}
              disabled={!$.can({ type: "waste" })}
            >
              Waste
            </Button>
          </div>
        </Card>
      </div>
    </div>
  );
}

function CalibratingXYScreen({ $, send }: TrayPageMachine) {
  const api = $.context.api;
  const ctx = $.context;
  const { src } = useWebP(api, ctx.imageRef);

  const maxCount = ctx.tray.slotCountX * ctx.tray.slotCountY - 1;
  const pickPos = useMemo(
    () => getTraySlotPos(ctx.tray, ctx.testing.pickupNr),
    [ctx.tray, ctx.testing.pickupNr],
  );

  function onXY(deltaX: number, deltaY: number) {
    if (!$.can({ type: "set.tray" })) {
      return;
    }

    // const [lastX, lastY] = $.context.tray.lastPosition ?? [100, 450];
    const { lastUsedX, lastUsedY } = $.context.tray;
    const x = decimal(lastUsedX + deltaX);
    console.log("X", x, "lastUsedX", lastUsedX, "deltaX", deltaX);
    const y = decimal(lastUsedY + deltaY);

    send({ type: "set.tray", lastUsedX: x, lastUsedY: y });
    send({ type: "move" });
  }

  const { src: emptySrc } = useWebP(api, $.context.tray.slotEmptyImage);
  const { src: filledSrc } = useWebP(api, $.context.tray.slotFilledImage);

  return (
    <div className="grid grid-cols-[auto_1fr] gap-4 content-start">
      <div>
        <CameraSidebar
          src={src}
          error={$.context.error}
          retry={() => send({ type: "retry" })}
          retryDisabled={!$.can({ type: "retry" })}
          className="w-[300px]"
          args={$.context.cArgs}
          onArgs={(cArgs) => send({ type: "cArgs", cArgs })}
          onXY={onXY}
        />
      </div>

      <div className="flex flex-col gap-4">
        <Card title="Starting position" size="small" className="max-w-xl">
          <Descriptions
            items={[
              {
                label: "X",
                children: (
                  <InputNumber
                    max={400}
                    step={10}
                    size="small"
                    value={$.context.tray.lastUsedX ?? 0}
                    onChange={(value) => send({ type: "set.tray", lastUsedX: value })}
                    disabled={!$.can({ type: "set.tray" })}
                    onPressEnter={() => send({ type: "move" })}
                  />
                ),
              },
              {
                label: "Y",
                children: (
                  <InputNumber
                    max={500}
                    step={10}
                    size="small"
                    value={$.context.tray.lastUsedY ?? 0}
                    onChange={(value) => send({ type: "set.tray", lastUsedY: value })}
                    disabled={!$.can({ type: "set.tray" })}
                    onPressEnter={() => send({ type: "move" })}
                  />
                ),
              },
              {
                label: "Nr",
                children: (
                  <InputNumber
                    style={{ width: 300 }}
                    size="small"
                    min={0}
                    max={maxCount}
                    suffix={`/${maxCount}`}
                    value={$.context.testing.pickupNr}
                    onChange={(value) => send({ type: "set.testing", pickupNr: value })}
                    disabled={!$.can({ type: "set.testing" })}
                    onPressEnter={() => send({ type: "move" })}
                  />
                ),
              },
            ]}
          />
        </Card>
        {JSON.stringify($.value, null, 2)}

        <Card title="Delta positions" size="small" className="max-w-xl">
          <Descriptions
            column={2}
            items={[
              {
                label: "X",
                children: (
                  <InputNumber
                    size="small"
                    value={$.context.tray.slotDeltaX}
                    onChange={(value) => send({ type: "set.tray", slotDeltaX: value })}
                    disabled={!$.can({ type: "set.tray" })}
                    onPressEnter={() => send({ type: "move" })}
                  />
                ),
              },
              {
                label: "Y",
                children: (
                  <InputNumber
                    size="small"
                    value={$.context.tray.slotDeltaY}
                    onChange={(value) => send({ type: "set.tray", slotDeltaY: value })}
                    disabled={!$.can({ type: "set.tray" })}
                    onPressEnter={() => send({ type: "move" })}
                  />
                ),
              },
              {
                label: "Calculated pick X",
                children: pickPos.x,
              },
              {
                label: "Calculated pick Y",
                children: pickPos.y,
              },
            ]}
          />
        </Card>

        <Card
          title="Offset Z"
          size="small"
          className="max-w-xl"
          extra={
            <Checkbox
              value={$.matches({ calibratingXY: "testingZ" })}
              onChange={(e) =>
                e.target.checked ? send({ type: "testZ" }) : send({ type: "stop" })
              }
            >
              Test z offset
            </Checkbox>
          }
        >
          <Descriptions
            column={2}
            items={[
              {
                label: "Z",
                children: (
                  <InputNumber
                    size="small"
                    value={$.context.tray.offsetZ}
                    onChange={(value) => send({ type: "set.tray", offsetZ: value })}
                    disabled={!$.can({ type: "set.tray" })}
                  />
                ),
              },
              {
                label: "Test nozzle",
                children: (
                  <Select
                    size="small"
                    value={$.context.tray.offsetZ}
                    onChange={(value) => send({ type: "set.testing", nozzleId: value })}
                    disabled={!$.can({ type: "set.testing" })}
                  />
                ),
              },
            ]}
          />
        </Card>

        <div className="flex justify-between gap-4">
          <Card
            size="small"
            title="Filled Slot"
            className="aspect-square"
            styles={{ body: { padding: 0 } }}
            cover={
              emptySrc ? (
                <Image src={emptySrc} />
              ) : (
                <Empty className="w-[240px]! aspect-square flex content-center" />
              )
            }
            actions={[
              <DeleteFilled
                key="delete"
                onClick={() => send({ type: "set.tray", slotEmptyImage: null })}
                disabled={!$.can({ type: "set.tray", slotEmptyImage: null })}
              />,
              <ReloadOutlined
                key="retake"
                onClick={() => send({ type: "retakeEmpty" })}
                disabled={!$.can({ type: "retakeEmpty" })}
              />,
            ]}
          />
          <Card
            size="small"
            title="Filled Slot"
            className="aspect-square"
            styles={{ body: { padding: 0 } }}
            cover={
              filledSrc ? (
                <Image src={filledSrc} />
              ) : (
                <Empty className="w-[240px]! aspect-square flex content-center" />
              )
            }
            actions={[
              <DeleteFilled
                key="delete"
                onClick={() => send({ type: "set.tray", slotFilledImage: null })}
                disabled={!$.can({ type: "set.tray", slotFilledImage: null })}
              />,
              <ReloadOutlined
                key="retake"
                onClick={() => send({ type: "retakeFull" })}
                disabled={!$.can({ type: "retakeFull" })}
              />,
            ]}
          />
        </div>

        <Card size="small">
          <div className="gap-2 flex items-center">
            <Button
              loading={$.matches("saving")}
              type={$.can({ type: "save" }) ? "primary" : "default"}
              disabled={!$.can({ type: "save" }) || $.context.saved}
              onClick={() => send({ type: "save" })}
            >
              Save
            </Button>

            <div className="flex-1"></div>
            <Button
              type="link"
              onClick={() => send({ type: "back" })}
              disabled={!$.can({ type: "back" })}
              icon={<ArrowLeftOutlined />}
            >
              Return
            </Button>
            <Button
              type="primary"
              onClick={() => send({ type: "move" })}
              disabled={!$.can({ type: "move" })}
            >
              Move
            </Button>
          </div>
        </Card>
      </div>
    </div>
  );
}
