import { Button, Card, Form, InputNumber } from "antd";
import { useEffect } from "react";
import type { TransformXYZC } from "@/bindings";
import { unwrap, useFn } from "@/lib/api";
import { assert } from "@/lib/assert";
import { useApi } from "@/lib/use-api";
import type { PickupParamsProps } from "./page";

type OffsetDoneForm = {
  sizeX: number;
  sizeY: number;
  sizeZ: number;
};

export function PickupParamsSizes({ api, state, $state }: PickupParamsProps) {
  const { data } = useApi(() => api.db.compDefs.get.query(state.compDefId));
  const { run: submit, running } = useFn(async (values: OffsetDoneForm) => {
    assert(data, "`data` is required");
    assert(state.compDefId, "`compDefId` is required");
    assert(state.params, "`compDefId` is required");

    await api.db.compDefs.set
      .mutate(state.compDefId, {
        ...data,
        feederParams: { confirmed: false, offset: state.params },
        sizeX: values.sizeX,
        sizeY: values.sizeY,
        sizeZ: values.sizeZ,
      })
      .then(unwrap);

    $state({ step: "done" });
  });

  if (!data) {
    return null;
  }

  return (
    <Card
      className="w-xl m-auto"
      title="Offset XY"
    >
      <Form
        name="basic"
        labelCol={{ span: 5 }}
        initialValues={{ sizeX: data.sizeX, sizeY: data.sizeY, sizeZ: data.sizeZ }}
        onFinish={submit}
        autoComplete="off"
      >
        <Form.Item<OffsetDoneForm>
          label="Size X"
          name="sizeX"
        >
          <InputNumber<number> />
        </Form.Item>

        <Form.Item<OffsetDoneForm>
          label="Size Y"
          name="sizeY"
        >
          <InputNumber<number> />
        </Form.Item>

        <Form.Item<OffsetDoneForm>
          label="Size Z"
          name="sizeZ"
        >
          <InputNumber<number> />
        </Form.Item>

        <Form.Item label={null}>
          <Button
            loading={running}
            type="primary"
            htmlType="submit"
          >
            Save
          </Button>
        </Form.Item>
      </Form>
    </Card>
  );
}
