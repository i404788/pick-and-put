"use client";

import { useMachine } from "@xstate/react";
import { Button, Card, Descriptions, Input, InputNumber } from "antd";
import { useParams } from "next/navigation";
import { useContext } from "react";
import { CameraSidebar } from "@/components/camera-sidebar";
import { ApiContext } from "@/components/layouts/context-provider";
import { useWebP } from "@/lib/api";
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

  function onXY(deltaX: number, deltaY: number) {
    if (!$.can({ type: "setPos" })) {
      return;
    }

    const { x, y } = $.context.position;
    send({ type: "setPos", x: x + deltaX, y: y + deltaY });
    send({ type: "move" });
  }

  if ($.matches("delta")) {
    return (
      <div className="grid grid-cols-[auto_1fr] gap-4 content-start">
        <CameraSidebar
          src={src}
          errored={$.matches({ delta: "capturingFailed" })}
          retry={() => send({ type: "retry" })}
          retryDisabled={!$.can({ type: "retry" })}
          className="w-[300px]"
          args={$.context.cArgs}
          onArgs={(cArgs) => send({ type: "cArgs", cArgs })}
          onXY={onXY}
        />

        <div className="flex flex-col gap-4">
          <Card className="max-w-xl">
            <Descriptions
              title="Starting position (temp)"
              column={3}
              items={[
                {
                  label: "X",
                  children: (
                    <InputNumber
                      max={400}
                      step={10}
                      size="small"
                      value={$.context.position.x}
                      onChange={(value) => send({ type: "setPos", x: value })}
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
                      value={$.context.position.y}
                      onChange={(value) => send({ type: "setPos", y: value })}
                      disabled={!$.can({ type: "set" })}
                      onPressEnter={() => send({ type: "move" })}
                    />
                  ),
                },
                {
                  label: "Count",
                  children: (
                    <InputNumber
                      size="small"
                      min={0}
                      max={$.context.tray.slotCountX * $.context.tray.slotCountY}
                      suffix={`/${$.context.tray.slotCountX * $.context.tray.slotCountY}`}
                      value={$.context.count}
                      onChange={(value) => send({ type: "setCount", count: value })}
                      disabled={!$.can({ type: "set" })}
                      onPressEnter={() => send({ type: "move" })}
                    />
                  ),
                },
              ]}
            />
          </Card>
          <Card className="max-w-xl">
            <Descriptions
              title="Delta positions"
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
                  label: "Cam X",
                  children: $.context.position.x + $.context.tray.slotDeltaX * $.context.count,
                },
                {
                  label: "Cam Y",
                  children: $.context.position.y + $.context.tray.slotDeltaY * $.context.count,
                },
              ]}
            />
            <div className="mt-4 gap-2 flex justify-end">
              <Button
                type="primary"
                onClick={() => send({ type: "back" })}
                disabled={!$.can({ type: "back" })}
              >
                Done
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

      <div className="mt-4 flex justify-end gap-2">
        <Button
          type={$.can({ type: "save" }) ? "default" : "primary"}
          onClick={() => send({ type: "calibrate" })}
        >
          Calibrate deltas
        </Button>
        <Button
          loading={$.matches("saving")}
          type={$.can({ type: "save" }) ? "primary" : "default"}
          disabled={!$.can({ type: "save" })}
          onClick={() => send({ type: "save" })}
        >
          Save
        </Button>
      </div>
    </Card>
  );
}
