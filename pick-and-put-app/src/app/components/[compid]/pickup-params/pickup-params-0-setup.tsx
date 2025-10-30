import { Button, Card, Form, Select } from "antd";
import { SelectFeeder } from "@/components/select-feeder";
import { unwrap, useFn } from "@/lib/api";
import { NOZZLE_OPTIONS } from "@/lib/nozzles";
import type { PickupParamsProps } from "./page";

type SetupType = {
  nozzleId: number;
  feederId: string;
};

export function PickupParamsSetup({ api, state, $state }: PickupParamsProps) {
  const { run: onFinish, running } = useFn(async (values: SetupType) => {
    const feeder = await api.db.feeders.get.query(values.feederId).then(unwrap);
    const compDef = await api.db.compDefs.get.query(state.compDefId).then(unwrap);

    const origin = feeder.origin;
    if (feeder.behaviour.kind === "Tray") {
      const dataTray = await api.db.trays.get.query(feeder.behaviour.tray_id).then(unwrap);

      const { slotCountX, slotCountY, slotDeltaX, slotDeltaY } = dataTray;
      const slot = feeder.behaviour.filled_slots[0] ?? 0;

      origin.position.x += (slot % slotCountX) * slotDeltaX + slotDeltaX / 2;
      origin.position.y -= Math.floor(slot / slotCountY) * slotDeltaY + slotDeltaY / 2;

      state.dataTray = dataTray;
    }

    $state({
      ...state,
      step: "offsetXY",
      feeder: origin,
      params: compDef.feederParams?.offset ?? { c: 0, position: { x: 0, y: 0, z: 0 } },
      nozzleId: values.nozzleId,
      feederId: values.feederId,
      dataFeeder: feeder,
    });
  });

  return (
    <Card
      className="w-xl m-auto"
      title="Setup"
    >
      <Form
        name="basic"
        labelCol={{ span: 5 }}
        initialValues={{ nozzleId: state.nozzleId, feederId: state.feederId }}
        onFinish={onFinish}
        autoComplete="off"
      >
        <Form.Item<SetupType>
          label="Nozzle ID"
          name="nozzleId"
          rules={[{ required: true, message: "Required" }]}
        >
          <Select
            showSearch
            placeholder="Please select nozzle"
            options={NOZZLE_OPTIONS}
          />
        </Form.Item>

        <Form.Item<SetupType>
          label="Feeder ID"
          name="feederId"
          rules={[{ required: true, message: "Required" }]}
        >
          <SelectFeeder />
        </Form.Item>

        <Form.Item label={null}>
          <Button
            type="primary"
            htmlType="submit"
            loading={running}
          >
            Submit
          </Button>
        </Form.Item>
      </Form>
    </Card>
  );
}
