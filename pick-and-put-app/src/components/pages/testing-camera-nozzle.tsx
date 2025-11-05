"use client";
import { Button, Card, Radio } from "antd";
import { useState } from "react";
import type { CameraSide } from "@/bindings";
import { type Api, getWebP, unwrap } from "@/lib/api";
import { CrossedImage } from "../camera-sidebar";

export function TestingCameraNozzle({ api }: { api: Api }) {
  const [nozzleId, $nozzleId] = useState(1);
  const [side, $side] = useState<CameraSide>("Back");
  const [loading, $loading] = useState(false);
  const [url, $url] = useState<URL>();

  async function submit() {
    try {
      $loading(true);
      const image = await api.camera.captureNozzle
        .query(nozzleId, side, {
          flash_inner: true,
          flash_middle: true,
          flash_outer: true,
        })
        .then(unwrap)
        .then((img) => getWebP(img));

      $url(image);
    } finally {
      $loading(false);
    }
  }

  return (
    <Card title="Nozzles">
      <div className="grid gap-2">
        <Radio.Group
          block
          value={nozzleId}
          optionType="button"
          buttonStyle="solid"
          onChange={(nozzle) => $nozzleId(+nozzle.target.value)}
          options={Array.from({ length: 8 }, (_, i) => ({
            label: i + 1,
            value: i + 1,
          }))}
        />

        <Radio.Group
          block
          value={side}
          optionType="button"
          buttonStyle="solid"
          onChange={(event) => $side(event.target.value)}
          options={[
            { label: "Back", value: "Back" },
            { label: "Front", value: "Front" },
          ]}
        />

        <Button
          className="w-full"
          onClick={submit}
        >
          Capture
        </Button>

        <div className="aspect-square bg-red-100 flex-1 object-contain">
          <CrossedImage
            key={url}
            src={url}
          />
        </div>
      </div>
    </Card>
  );
}
