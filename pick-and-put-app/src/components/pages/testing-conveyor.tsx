"use client";
import { Button, Card, Divider, InputNumber, Radio } from "antd";
import { useState } from "react";
import { type Api, unwrap } from "@/lib/api";

export function TestingConveyor({ api }: { api: Api }) {
  const [trackId, $trackId] = useState(1);
  const [size, $size] = useState(70);

  async function move() {
    await api.conveyor.moveTo
      .mutate({
        track: trackId,
        board_size: 300,
      })
      .then(unwrap);
  }

  async function setSize() {
    await api.conveyor.setTrackSize.mutate(size).then(unwrap);
  }

  async function raise() {
    await api.conveyor.action.mutate("Raise");
  }

  async function lower() {
    await api.conveyor.action.mutate("Lower");
  }

  async function unblock() {
    await api.conveyor.action.mutate("Unblock");
  }

  async function block() {
    await api.conveyor.action.mutate("Block");
  }

  return (
    <Card title="Conveyor">
      <div className="grid gap-2">
        <div className="flex gap-2">
          <Radio.Group
            block
            className="flex-1"
            value={trackId}
            optionType="button"
            buttonStyle="solid"
            onChange={(ev) => $trackId(+ev.target.value)}
            options={Array.from({ length: 3 }, (_, i) => ({
              label: i + 1,
              value: i + 1,
            }))}
          />

          <Button className="flex-1" onClick={move}>
            Move
          </Button>
        </div>

        <Divider size="small" />

        <div className="flex gap-2 items-center">
          Middle track:
          <Button onMouseDown={raise} onMouseUp={lower}>
            Raise
          </Button>
          <Button onMouseDown={block} onMouseUp={unblock}>
            Block
          </Button>
        </div>

        <Divider size="small" />
        <InputNumber value={size} onChange={$size} onPressEnter={setSize} min={50} max={200} />
        <Button onClick={setSize}>Set size</Button>
      </div>
    </Card>
  );
}
