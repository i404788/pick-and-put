"use client";

import { CameraFilled } from "@ant-design/icons";
import { Button, Card, Descriptions, Divider, Empty, Image, Input, InputNumber, Tag } from "antd";
import Link from "next/link";
import { useParams, useRouter } from "next/navigation";
import { useContext, useEffect, useState } from "react";
// import { FeederParams } from "@/app/feeder-params/[paramId]/page";
import { ApiContext } from "@/components/layouts/context-provider";
import { unwrap, useWebP } from "@/lib/api";
import { useApi } from "@/lib/use-api";
import { PickupParamsDescription } from "./pickup-params-description";

export default function ComponentPage() {
  const id = useParams().compid as string;
  const api = useContext(ApiContext);
  const router = useRouter();

  const { data: component } = useApi(api.db.compDefs.get, id);
  const { src: imageSrc } = useWebP(component?.image);

  const [sizeZ, setSizeZ] = useState(component?.sizeZ ?? 0);
  useEffect(() => setSizeZ(component?.sizeZ ?? 0), [component]);
  async function submitSizeZ() {
    if (!component) return;
    await api.db.compDefs.put
      .mutate({
        ...component,
        sizeZ: sizeZ ?? null,
      })
      .then(unwrap);
  }

  if (!component) return <div>Loading...</div>;

  return (
    <div className="grid gap-4 grid-cols-[auto_1fr] items-start">
      <div className="w-[364px]">
        {imageSrc ? (
          <Image src={imageSrc} alt={component.name} loading="lazy" />
        ) : (
          <Empty description="No image available" image={null}>
            <Button
              type="primary"
              onClick={() => router.push(`/components/${id}/capture-image`)}
              icon={<CameraFilled />}
            >
              Capture Now
            </Button>
          </Empty>
        )}
      </div>

      <div className="grid gap-8">
        <Card title={component.name}>
          <Descriptions
            items={[
              {
                label: "Size X",
                children: `${component.sizeX ?? "-"} mm`,
              },
              {
                label: "Size Y",
                children: `${component.sizeY ?? "-"} mm`,
              },
              {
                label: "Size Z",
                children: (
                  <InputNumber
                    value={sizeZ}
                    onChange={(e) => setSizeZ(e!)}
                    onPressEnter={submitSizeZ}
                    suffix="mm"
                    size="small"
                  />
                ),
              },
              {
                label: "Allowed Nozzles",
                children: component.allowedNozzleIds?.join(", ") ?? "All",
              },
              {
                label: "Values",
                span: "filled",
                children: (
                  <div className="flex mt-0.5 flex-wrap gap-1">
                    {component.values.map((val) => (
                      <Tag className="text-xs! m-0!" key={val}>
                        {val}
                      </Tag>
                    ))}
                  </div>
                ),
              },
            ]}
          />

          <Divider />

          <p className="opacity-50">{component.description}</p>
        </Card>

        <Card
          title="Feeder params"
          extra={
            <Link href={`/components/${id}/pickup-params?type=feeder`}>
              <Button className="mt-2" size="small" type="link">
                Configure
              </Button>
            </Link>
          }
        >
          {component.feederParams ? (
            <PickupParamsDescription params={component.feederParams} />
          ) : (
            <Empty
              image={Empty.PRESENTED_IMAGE_SIMPLE}
              description={
                <Link href={`/components/${id}/pickup-params?type=feeder`}>
                  <Button className="mt-2" size="small" color="primary" variant="filled">
                    Create Now
                  </Button>
                </Link>
              }
            />
          )}
        </Card>

        {/* {component.feederParamId ? (
          <FeederParams id={component.feederParamId} />
        ) : (
          <Empty>
            <Button type="primary" loading={creating} onClick={createParams}>
              Create Now
            </Button>
          </Empty>
        )} */}
      </div>
    </div>
  );
}
