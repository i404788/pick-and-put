import { Button, Card, Form, InputNumber } from "antd";
import { funnel } from "remeda";
import { CameraSidebar } from "@/components/camera-sidebar";
import { fromPxToMm } from "@/lib/from-px-to-mm";
import type { PickupParamsPageProps } from "./page";

export function ParamsOffsetZ({ $, send }: PickupParamsPageProps) {
  const { value, imageRef, imageRect } = $.context;

  const { call: move } = funnel(() => send({ type: "move" }), {
    minQuietPeriodMs: 500,
    triggerAt: "end",
  });

  return (
    <div className="grid gap-4 grid-cols-[auto_1fr] ">
      <CameraSidebar
        src={$.context.imageUrl}
        imageEntry={$.context.imageUrl ? undefined : imageRef}
        args={{
          value: $.context.captureArgs,
          onChange: (args) => send({ type: "set.captureArgs", args }),
        }}
        retry={{
          disabled: $.can({ type: "retry" }),
          onClick: () => send({ type: "retry" }),
        }}
      />

      <Card title="Offset Z">
        <Form labelCol={{ span: 4 }}>
          <Form.Item label="Z">
            <InputNumber
              value={value.offset?.position.z}
              step={0.2}
              min={-5}
              max={20}
              className="w-full!"
              disabled={!$.can({ type: "set.offsetZ" })}
              onChange={(offsetZ) => {
                send({ type: "set.offsetZ", offsetZ });
                move();
              }}
            />
          </Form.Item>

          {imageRect && (
            <>
              <Form.Item label="Width">
                <InputNumber
                  className="w-full!"
                  value={fromPxToMm(imageRect.width, "Back").toFixed(2)}
                  suffix="mm"
                  readOnly
                />
              </Form.Item>

              <Form.Item label="Height">
                <InputNumber
                  className="w-full!"
                  value={fromPxToMm(imageRect.height, "Back").toFixed(2)}
                  suffix="mm"
                  readOnly
                />
              </Form.Item>

              <Form.Item label="Angle">
                <InputNumber
                  className="w-full!"
                  value={fromPxToMm(imageRect.rotation, "Back").toFixed(2)}
                  suffix="°"
                  readOnly
                />
              </Form.Item>
            </>
          )}

          <div className="flex justify-end gap-2">
            <Button
              variant="filled"
              disabled={!$.can({ type: "refresh.feeder" })}
              onClick={() => send({ type: "refresh.feeder" })}
            >
              Refresh feeder
            </Button>
            <Button
              variant="filled"
              color={imageRef ? "default" : "primary"}
              disabled={!$.can({ type: "capture" })}
              onClick={() => send({ type: "capture" })}
            >
              Pickup & Capture
            </Button>
            <Button
              type="primary"
              disabled={!$.can({ type: "finish" })}
              onClick={() => send({ type: "finish" })}
            >
              Finish
            </Button>
          </div>
        </Form>
      </Card>
    </div>
  );
}
