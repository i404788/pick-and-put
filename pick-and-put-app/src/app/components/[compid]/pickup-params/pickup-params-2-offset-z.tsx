import { Button, Card, Form, InputNumber } from "antd";
import { useEffect } from "react";
import type { TransformXYZC } from "@/bindings";
import { unwrap } from "@/lib/api";
import { assert } from "@/lib/assert";
import { useApi } from "@/lib/use-api";
import type { PickupParamsProps } from "./page";

function sumXYZC(...values: TransformXYZC[]): TransformXYZC {
  if (values.length === 0) return { c: 0, position: { x: 0, y: 0, z: 0 } };
  if (values.length === 1) return values[0];

  const [first, ...rest] = values;

  return rest.reduce(
    (a, b) => ({
      c: a.c + b.c,
      position: {
        x: (a.position.x ?? 0) + (b.position.x ?? 0),
        y: (a.position.y ?? 0) + (b.position.y ?? 0),
        z: (a.position.z ?? 0) + (b.position.z ?? 0),
      },
    }),
    first,
  );
}

type OffsetZForm = {
  z: number;
};

export function PickupParamsOffsetZ({ api, state, $state }: PickupParamsProps) {
  const params = state.params;
  assert(params, "params is required");

  useApi(async (state: PickupParamsProps["state"]) => {
    assert(state.nozzleId, "`nozzleId` is required");
    assert(state.feederId, "`feederId` is required");
    assert(state.feeder, "`feeder` is required");
    assert(state.params, "`params` is required");

    const { position } = sumXYZC(state.feeder, state.params);
    await api.nozzle.moveTo //
      .mutate({ id: state.nozzleId, position: position.z })
      .then(unwrap);
  }, state);

  useEffect(() => void startup(), []);
  async function startup() {
    assert(state.nozzleId, "`nozzleId` is required");
    assert(state.feederId, "`feederId` is required");
    assert(state.feeder, "`feeder` is required");
    assert(state.params, "`params` is required");

    const { position } = sumXYZC(state.feeder, state.params);
    await api.db.feeders.actuate //
      .mutate(state.feederId, "Open")
      .then(unwrap);

    await api.head.moveToWait
      .mutate({ x: position.x, y: position.y, align: { Nozzle: state.nozzleId } })
      .then(unwrap);
  }

  async function cancel() {
    await api.nozzle.reset.mutate();
    assert(state.feederId, "`feederId` is required");
    await api.db.feeders.actuate.mutate(state.feederId, "Close");
  }

  async function submit() {
    assert(state.feederId, "`feederId` is required");
    $state({ step: "sizes", params });
  }

  return (
    <Card
      className="w-xl m-auto"
      title="Offset XY"
    >
      <Form
        name="basic"
        labelCol={{ span: 5 }}
        initialValues={{ z: params.position.z }}
        onFinish={() => submit()}
        autoComplete="off"
      >
        <Form.Item<OffsetZForm>
          label="Z"
          name="z"
        >
          <InputNumber<number>
            step={0.1}
            onChange={(z) => {
              params.position.z = z ?? 0;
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
          <Button
            type="primary"
            onClick={cancel}
          >
            Cancel
          </Button>
        </Form.Item>
      </Form>
    </Card>
  );
}
