import { Descriptions, InputNumber, Tag } from "antd";
import type { PickupParams } from "@/bindings";
import { useState } from "react";

function toRadians (angle:number) {
  return angle * (Math.PI / 180);
}

function toDegrees (angle: number) {
  return angle * (180 / Math.PI);
}

export function PickupParamsDescription({ params, onChange, onPressEnter }: { params: PickupParams, onChange?: (v: PickupParams) => void, onPressEnter?: () => {} }) {
  const on_change = onChange ?? ((v) => {});
  return (
    <Descriptions
      items={[
        {
          label: "Offset X",
          children: `${(params?.offset?.position.x ?? 0).toFixed(2) ?? 0}mm`,
        },
        {
          label: "Offset Y",
          children: `${(params?.offset?.position.y ?? 0).toFixed(2) ?? 0}mm`,
        },
        {
          label: "Offset Z",
          children: `${(params?.offset?.position.z ?? 0).toFixed(2) ?? 0}mm`,
        },
        {
          label: "Pickup angle",
          children: (<InputNumber
                    value={toDegrees(params?.offset?.c ?? 0)}
                    onChange={(e) => {
                        on_change({ ...params!, offset: {...params.offset, c: toRadians(e ?? 0)}})
                    }}
                    onPressEnter={onPressEnter}
                    className="w-full!"
                    suffix="°"
                    size="small"
                  />) 
        },
        {
          label: "Status",
          children: params?.confirmed ? (
            <Tag color="green">Tested</Tag>
          ) : (
            <Tag color="red">Untested</Tag>
          ),
        },
      ]}
    />
  );
}
