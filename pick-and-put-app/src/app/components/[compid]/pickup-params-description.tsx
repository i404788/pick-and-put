import { Descriptions, Tag } from "antd";
import type { PickupParams } from "@/bindings";

export function PickupParamsDescription({ params }: { params: PickupParams }) {
  return (
    <Descriptions
      items={[
        {
          label: "Offset X",
          children: `${params.offsetX?.toFixed(2) ?? 0}mm`,
        },
        {
          label: "Offset Y",
          children: `${params.offsetY?.toFixed(2) ?? 0}mm`,
        },
        {
          label: "Offset Z",
          children: `${params.offsetZ?.toFixed(2) ?? 0}mm`,
        },
        {
          label: "Pickup angle",
          children: `${params.angle?.toFixed(2) ?? 0}mm`,
        },
        {
          label: "Status",
          children: params.confirmed ? (
            <Tag color="green">Tested</Tag>
          ) : (
            <Tag color="red">Untested</Tag>
          ),
        },
      ]}
    />
  );
}
