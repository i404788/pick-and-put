import { Button, Card, Form, InputNumber } from "antd";
import { useEffect, useState } from "react";
import { CaptureArgs, TransformXYZC } from "@/bindings";
import { CameraSidebar } from "@/components/camera-sidebar";
import { useCaptureArgs } from "@/components/capture-args";
import { unwrap } from "@/lib/api";
import { assert } from "@/lib/assert";
import { useApi } from "@/lib/use-api";
import type { PickupParamsProps } from "./page";

export function sumXYZC(...values: TransformXYZC[]): TransformXYZC {
  if (values.length === 0) return { c: 0, position: { x: 0, y: 0, z: 0 } };
  if (values.length === 1) return values[0];

  const [first, ...rest] = values;


  return rest.reduce(
    (a, b) => {
      let invac = Math.PI*2-a.c;
      let bx = (b.position.x ?? 0);
      let by = (b.position.y ?? 0);
      return {
        c: a.c + b.c,
        position: {
          x: (a.position.x ?? 0) + Math.cos(invac) * bx - Math.sin(invac) * by,
          y: (a.position.y ?? 0) + Math.sin(invac) * bx + Math.cos(invac) * by,
          z: (a.position.z ?? 0) + (b.position.z ?? 0),
        },
      }},
    first,
  );
}

type OffsetXYForm = {
  x: number;
  y: number;
};

export function PickupParamsOffsetXY({ api, state, $state }: PickupParamsProps) {
  const [args, $args] = useCaptureArgs();
  const [cameraKey, $cameraKey] = useState(0);
  const params = state.params;
  assert(params, "params is required");

  useEffect(() => {
    api.nozzle.reset.mutate().then(unwrap);
  }, []);

  const {
    data: imageEntry,
    loading,
    reload,
  } = useApi(
    async (state: PickupParamsProps["state"], args: CaptureArgs) => {
      assert(state.feeder, "feeder is required");
      assert(state.params, "params is required");

      const { position } = sumXYZC(state.feeder, state.params);

      return api.camera.captureXY
        .query({ x: position.x, y: position.y, align: "CamLeft" }, args)
        .then(unwrap);
    },
    state,
    args,
  );

  return (
    <div className="grid gap-4 grid-cols-[auto_1fr] items-start w-5xl">
      <CameraSidebar
        className="w-64"
        imageEntry={imageEntry}
        onXY={(x, y) => {
          params.position.x -= x;
          params.position.y -= y;
          $state({ params });
          $cameraKey((k) => k + 1);
        }}
        args={{ value: args, onChange: $args }}
        retry={{ disabled: loading, onClick: reload }}
        loading={loading}
      />

      <Card
        className="w-xl m-auto"
        title="Offset XY"
      >
        <Form
          key={cameraKey}
          name="basic"
          labelCol={{ span: 5 }}
          initialValues={{ x: params.position.x, y: params.position.y }}
          onFinish={() => $state({ step: "offsetZ", params })}
          autoComplete="off"
        >
          <Form.Item<OffsetXYForm>
            label="X"
            name="x"
          >
            <InputNumber<number>
              value={params.position.x}
              precision={2}
              onChange={(x) => {
                params.position.x = x ?? 0;
                $state({ params });
              }}
            />
          </Form.Item>

          <Form.Item<OffsetXYForm>
            label="Y"
            name="y"
          >
            <InputNumber<number>
              value={params.position.y}
              precision={2}
              onChange={(y) => {
                params.position.y = y ?? 0;
                $state({ params });
              }}
            />
          </Form.Item>

          <Form.Item label={null}>
            <Button
              type="primary"
              htmlType="submit"
            >
              Next
            </Button>
          </Form.Item>
        </Form>
      </Card>
    </div>
  );
}
