import { Button, Card, Cascader, Form, Select } from "antd";
import { useState } from "react";
import { NOZZLE_OPTIONS, repeat } from "@/lib/nozzles";
import type { PickupParamsPageProps } from "./page";

export function ParamsSetup({ $, send }: PickupParamsPageProps) {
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
                  label: "Feeder 1-30",
                  children: repeat(30).map((n) => ({
                    label: `Feeder ${n}`,
                    value: n,
                  })),
                },
                {
                  value: "feeders-back",
                  label: "Feeder 31-60",
                  children: repeat(30).map((n) => ({
                    label: `Feeder ${n + 30}`,
                    value: n + 30,
                  })),
                },
              ]}
            />
          </Form.Item>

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
