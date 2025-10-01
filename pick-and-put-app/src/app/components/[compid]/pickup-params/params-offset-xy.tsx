import { Button, Card, Form, InputNumber } from "antd";
import { CameraSidebar } from "@/components/camera-sidebar";
import type { PickupParamsPageProps } from "./page";

export function ParamsOffsetXY({ $, send }: PickupParamsPageProps) {
  const { value, imageRef } = $.context;

  return (
    <div className="grid gap-4 grid-cols-[auto_1fr] items-start">
      <CameraSidebar
        imageEntry={imageRef}
        onXY={(x, y) =>
          send({
            type: "set.offsetXY",
            offsetX: (value.offset?.position?.x ?? 0) - x,
            offsetY: (value.offset?.position?.y ?? 0) - y,
          })
        }
        args={{
          value: $.context.captureArgs,
          onChange: (args) => send({ type: "set.captureArgs", args }),
        }}
        retry={{
          disabled: $.can({ type: "retry" }),
          onClick: () => send({ type: "retry" }),
        }}
      />

      <Card title="Offset XY">
        <Form>
          <Form.Item label="X">
            <InputNumber
              value={value.offset?.position.x}
              disabled={!$.can({ type: "set.offsetXY" })}
              onChange={(offsetX) => send({ type: "set.offsetXY", offsetX })}
            />
          </Form.Item>
          <Form.Item label="Y">
            <InputNumber
              value={value.offset?.position.y}
              disabled={!$.can({ type: "set.offsetXY" })}
              onChange={(offsetY) => send({ type: "set.offsetXY", offsetY })}
            />
          </Form.Item>

          <div className="flex justify-end">
            <Button
              type="primary"
              disabled={!$.can({ type: "next" })}
              onClick={() => send({ type: "next" })}
            >
              Next
            </Button>
          </div>
        </Form>
      </Card>
    </div>
  );
}
