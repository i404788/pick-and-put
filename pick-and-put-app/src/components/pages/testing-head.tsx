"use client";
import { AimOutlined, CameraFilled } from "@ant-design/icons";
import { Button, Card, InputNumber, Radio } from "antd";
import { useEffect, useState } from "react";
import type { Align, HeadMoveTo, HeadPosition } from "@/bindings";
import { type Api, unwrap } from "@/lib/api";

type InnerAlign = Align | number;
export function TestingHead({ api }: { api: Api }) {
  const [args, $args] = useState<HeadMoveTo>({
    align: null!, // Not used!
    x: 0,
    y: 0,
  });

  const [align, $align] = useState<InnerAlign>("Center");
  const [pos, $pos] = useState<HeadPosition>();

  useEffect(
    () =>
      api.head.subscribePos.subscribe({
        on_data(data) {
          $pos(data);
        },
      }),
    [api],
  );

  // ws.useEffect((msg) => {
  // 	if (msg.type !== "HeadPosition") return;
  // 	const pos = msg.intoHeadPosition();
  // 	if (!x || !y) {
  // 		$x(Math.round(pos.current_x));
  // 		$y(Math.round(pos.current_y));
  // 	}
  // 	$current_x(Math.round(pos.current_x * 1000) / 1000);
  // 	$current_y(Math.round(pos.current_y * 1000) / 1000);
  // });

  useEffect(() => {
    if (typeof window === "undefined") {
      return;
    }

    api.head.getPos
      .query()
      .then(unwrap)
      .then((pos) => {
        $pos(pos);
        $args({
          ...args,
          x: pos.current_x,
          y: pos.current_y,
        });
      });
  }, [api]);

  async function move() {
    const alignValue = typeof align === "number" ? { Nozzle: align } : align;

    await api.head.moveToWait.mutate({ ...args, align: alignValue }).then(unwrap);
  }

  return (
    <Card title="Head">
      <div
        className="grid gap-2"
        onKeyDown={(e) => {
          if (e.key === "Enter") {
            move();
          }
        }}
      >
        <Radio.Group
          block
          size="small"
          value={align}
          optionType="button"
          buttonStyle="solid"
          onChange={(e) => $align(e.target.value)}
          options={[
            {
              label: <CameraFilled />,
              value: "CamLeft",
            },
            ...Array.from({ length: 4 }, (_, i) => ({
              label: i + 1,
              value: i + 1,
            })),
            {
              label: <AimOutlined />,
              value: "Center",
            },
            ...Array.from({ length: 4 }, (_, i) => ({
              label: i + 5,
              value: i + 5,
            })),
            {
              label: <CameraFilled />,
              value: "CamRight",
            },
          ]}
        />

        <InputNumber
          addonBefore="x"
          addonAfter={pos?.current_x ?? "??"}
          onChange={(x) => $args({ ...args, x: x ?? 0 })}
          value={args.x}
        />

        <InputNumber
          addonBefore="y"
          addonAfter={pos?.current_y ?? "??"}
          onChange={(y) => $args({ ...args, y: y ?? 0 })}
          value={args.y}
        />

        <Button type="primary" className="w-full" onClick={move}>
          Test movement
        </Button>
      </div>
    </Card>
  );
}
