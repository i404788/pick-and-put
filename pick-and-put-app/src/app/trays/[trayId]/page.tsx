"use client";

import {
  ArrowLeftOutlined,
  ControlOutlined,
  DeleteFilled,
  ReloadOutlined,
  SaveOutlined,
  ToolOutlined,
} from "@ant-design/icons";
import { useMachine } from "@xstate/react";
import { Button, Card, Descriptions, Empty, Image, Input, InputNumber, Tag } from "antd";
import { useParams } from "next/navigation";
import { useContext, useMemo } from "react";
import type { PnpError } from "@/bindings";
import { CameraSidebar } from "@/components/camera-sidebar";
import { ApiContext } from "@/components/layouts/context-provider";
import { useWebP } from "@/lib/api";
import { decimal } from "@/lib/decimal";
import createTraySm from "./calibrate-tray.sm";

export default function CreateTrayPage() {
  const api = useContext(ApiContext);
  const trayId = useParams().trayId as string;
  const [$, send] = useMachine(createTraySm, {
    input: {
      trayId: trayId !== "new" ? trayId : undefined,
      api,
    },
  });

  const { src } = useWebP(api, $.context.imageRef);

  const maxCount = $.context.tray.slotCountX * $.context.tray.slotCountY - 1;
  const pickPos = useMemo(() => {
    const count = $.context.count; // Adjust for zero-based index
    const { slotCountY, slotDeltaX, slotDeltaY, lastUsedX, lastUsedY } = $.context.tray;

    const slotY = count % slotCountY;
    const slotX = (count - slotY) / slotCountY;

    const x = decimal(lastUsedX + slotX * slotDeltaX, 2);
    const y = decimal(lastUsedY + slotY * slotDeltaY, 2);

    return { x, y };
  }, [$.context.tray, $.context.count]);

  function onXY(deltaX: number, deltaY: number) {
    if (!$.can({ type: "set" })) {
      return;
    }

    // const [lastX, lastY] = $.context.tray.lastPosition ?? [100, 450];
    const { lastUsedX, lastUsedY } = $.context.tray;
    const x = decimal(lastUsedX + deltaX);
    console.log("X", x, "lastUsedX", lastUsedX, "deltaX", deltaX);
    const y = decimal(lastUsedY + deltaY);

    send({ type: "set", lastUsedX: x, lastUsedY: y });
    send({ type: "move" });
  }

  function error(error?: PnpError) {
    if (!error) return undefined;
    if ("message" in error) {
      return String(error.message);
    } else {
      return error.kind;
    }
  }

  const { src: emptySrc } = useWebP(api, $.context.tray.slotEmptyImage);
  const { src: filledSrc } = useWebP(api, $.context.tray.slotFilledImage);

  if ($.matches("calibrating")) {
    return (
      <div className="grid grid-cols-[auto_1fr] gap-4 content-start">
        <div>
          <CameraSidebar
            src={src}
            error={error($.context.error)}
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
                      onChange={(value) => send({ type: "set", lastUsedX: value })}
                      disabled={!$.can({ type: "set" })}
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
                      onChange={(value) => send({ type: "set", lastUsedY: value })}
                      disabled={!$.can({ type: "set" })}
                      onPressEnter={() => send({ type: "move" })}
                    />
                  ),
                },
                {
                  label: "Count",
                  children: (
                    <InputNumber
                      style={{ width: 300 }}
                      size="small"
                      min={0}
                      max={maxCount}
                      suffix={`/${maxCount}`}
                      value={$.context.count}
                      onChange={(value) => send({ type: "setCount", count: value })}
                      disabled={!$.can({ type: "setCount" })}
                      onPressEnter={() => send({ type: "move" })}
                    />
                  ),
                },
              ]}
            />
          </Card>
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
                      onChange={(value) => send({ type: "set", slotDeltaX: value })}
                      disabled={!$.can({ type: "set" })}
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
                      onChange={(value) => send({ type: "set", slotDeltaY: value })}
                      disabled={!$.can({ type: "set" })}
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
                  onClick={() => send({ type: "set", slotEmptyImage: null })}
                  disabled={!$.can({ type: "set", slotEmptyImage: null })}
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
                  onClick={() => send({ type: "set", slotFilledImage: null })}
                  disabled={!$.can({ type: "set", slotFilledImage: null })}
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
                onChange={(e) => send({ type: "set", name: e.target.value })}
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
                onChange={(value) => send({ type: "set", slotCountX: value })}
              />
            ),
          },
          {
            label: "Slot count Y",
            children: (
              <InputNumber
                size="small"
                value={$.context.tray.slotCountY}
                onChange={(value) => send({ type: "set", slotCountY: value })}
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
          onClick={() => send({ type: "calibrate" })}
          disabled={!$.can({ type: "calibrate" })}
          icon={<ControlOutlined />}
        >
          Calibrate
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
