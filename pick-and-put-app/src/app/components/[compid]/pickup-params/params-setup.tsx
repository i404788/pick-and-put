import { Button, Card, Cascader, Form, Select } from "antd";
import { useEffect, useState } from "react";
import { NOZZLE_OPTIONS, repeat } from "@/lib/nozzles";
import { useApi } from "@/lib/use-api";
import type { PickupParamsPageProps } from "./page";

export function ParamsSetup({ $, send }: PickupParamsPageProps) {
  const { api } = $.context;
  const { data } = useApi(() => api.db.feeders.getAll.query());
  useEffect(() => {
    // Find first feeder which contains the correct fpId
    if (!data) return;
    for (const feeder of data) {
      if (!feeder.attached) continue;
      if (feeder.attached[0] !== $.context.compDefId) continue;
      return send({ type: "set.setup", feederId: feeder.id, feeder: feeder });
    }
  }, [data]);
  const { data: feederMap } = useApi(() => api.db.feeders.getFeeders.query());

  return (
    <div className="grid gap-4">
      <Card title="Setup">
        <Form>
          <Form.Item label="Nozzle" name="nozzleId">
            <Select
              showSearch
              placeholder="Please select nozzle"
              options={NOZZLE_OPTIONS}
              onChange={(value) => send({ type: "set.setup", nozzleId: value })}
            />
          </Form.Item>
          <Form.Item label="Feeder" name="feederId">
            <Cascader
              showSearch
              placeholder="Please select feeder"
              onChange={([namespace, id]) => send({ type: "set.setup", feederId: id })}
              options={Object.entries(feederMap ?? []).map(([namespace, feeders]) => ({
                      value: namespace,
                      label: namespace,
                      children: Object.entries(feeders!).map(([name, id]) => ({
                        label: name,
                        value: id
                      }))
                  }))
              }
            />
          </Form.Item>
          Found in: {$.context.feeder?.name}
          <div className="flex justify-end">
            <Button
              type="primary"
              disabled={!$.can({ type: "next" })}
              onClick={() => send({ type: "next" })}
            >
              Submit
            </Button>
          </div>
        </Form>
      </Card>
    </div>
  );
}
