"use client";
import { Button, Card, InputNumber, Radio, Slider } from "antd";
import { useEffect, useState } from "react";
import { funnel } from "remeda";
import { type Api, unwrap } from "@/lib/api";

export function TestingNozzles({ api }: { api: Api }) {
  const [id, setNozzleId] = useState(0);
  const [position, $position] = useState(2000);

  async function suckStart() {
    api.nozzle.action.mutate(id, "SuckStart").then(unwrap);
  }

  function suckStop() {
    api.nozzle.action.mutate(id, "SuckStop").then(unwrap);
  }

  function blow() {
    api.nozzle.action.mutate(id, "Blow").then(unwrap);
  }

  function down() {
    api.nozzle.moveTo.mutate({ id, position: 0 }).then(unwrap);
  }

  function up() {
    api.nozzle.moveTo.mutate({ id, position: 2006 }).then(unwrap);
  }

  function moveTo() {
    api.nozzle.moveTo.mutate({ id, position }).then(unwrap);
  }

  const [degrees, $degrees] = useState(0);
  async function rotate() {
    await api.nozzle.rotate.query({ id, degrees }).then(unwrap);
  }

  // const { call: rotateFn } = funnel(rotate, { triggerAt: "end", minQuietPeriodMs: 300 });
  // useEffect(() => rotateFn(), [degrees]);

  // const { call: moveToFn } = funnel(moveTo, { triggerAt: "end", minQuietPeriodMs: 300 });
  // useEffect(() => moveToFn(), [position]);

  return (
    <Card title="Nozzles">
      <div className="grid gap-2">
        <Radio.Group
          block
          value={id}
          optionType="button"
          buttonStyle="solid"
          onChange={(nozzle) => setNozzleId(+nozzle.target.value)}
          options={Array.from({ length: 8 }, (_, i) => ({
            label: i + 1,
            value: i + 1,
          }))}
        />

        <div className="flex gap-2">
          <Button className="w-full" onClick={suckStart}>
            Suck start
          </Button>
          <Button className="w-full" onClick={suckStop}>
            Suck stop
          </Button>
          <Button className="w-full" onClick={blow}>
            Blow
          </Button>
          <Button className="w-full" onMouseDown={down}>
            Nozzle down
          </Button>
          <Button className="w-full" onMouseDown={up}>
            Nozzle up
          </Button>
          <Button className="w-full" onMouseDown={rotate}>
            Rotate
          </Button>
        </div>

        <InputNumber value={degrees} step={10} onChange={$degrees} onPressEnter={() => rotate()} />

        <InputNumber
          value={position}
          step={10}
          min={-100}
          max={26000}
          onChange={$position}
          onPressEnter={() => moveTo()}
        />
      </div>
    </Card>
  );
}
