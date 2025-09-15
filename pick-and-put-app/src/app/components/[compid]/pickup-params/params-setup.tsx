import { Button, Card, Cascader, Form, Select } from "antd";
import { useEffect, useState } from "react";
import { NOZZLE_OPTIONS, repeat } from "@/lib/nozzles";
import { useApi } from "@/lib/use-api";
import type { PickupParamsPageProps } from "./page";

export function ParamsSetup({ $, send }: PickupParamsPageProps) {
  const { api } = $.context;
  const { data } = useApi(() => api.feeder.getAttached.query());
  useEffect(() => {
    if (!data) return;
    for (const [feederId, value] of Object.entries(data)) {
      if (!value) continue;
      if (value[0] !== $.context.compDefId) continue;
      send({ type: "set.setup", feederId: +feederId });
    }
  }, [data]);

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
              onChange={(value) => send({ type: "set.setup", feederId: value[value.length - 1] })}
              options={[
                {
                  value: "feeder-front",
                  label: "Feeder 1-33",
                  children: repeat(33).map((n) => ({
                    label: `Feeder ${n}`,
                    value: n,
                  })),
                },
                {
                  value: "feeders-back",
                  label: "Feeder 33-66",
                  children: repeat(33).map((n) => ({
                    label: `Feeder ${n + 33}`,
                    value: n + 33,
                  })),
                },
              ]}
            />
          </Form.Item>
          Found in: {$.context.feederId}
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
