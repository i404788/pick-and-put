import { Descriptions, InputNumber, Tag } from "antd";
import type { PickupParams } from "@/bindings";
import { useState } from "react";

export function PickupParamsDescription({ params, onChange, onPressEnter }: { params: PickupParams, onChange?: (v: PickupParams) => void, onPressEnter?: () => {} }) {
  const on_change = onChange ?? ((v) => {});
  return (
    <Descriptions
      items={[
        {
          label: "Offset X",
          children: `${(params?.offsetX ?? 0).toFixed(2) ?? 0}mm`,
        },
        {
          label: "Offset Y",
          children: `${(params?.offsetY ?? 0).toFixed(2) ?? 0}mm`,
        },
        {
          label: "Offset Z",
          children: `${(params?.offsetZ ?? 0).toFixed(2) ?? 0}mm`,
        },
        {
          label: "Pickup angle",
          children: (<InputNumber
                    value={params?.angle ?? 0}
                    onChange={(e) => {
                        on_change({ ...params!, angle: e ?? undefined })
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
