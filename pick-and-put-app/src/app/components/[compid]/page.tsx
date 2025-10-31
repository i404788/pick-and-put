"use client";

import { CameraFilled } from "@ant-design/icons";
import {
  Button,
  Card,
  Checkbox,
  Descriptions,
  Divider,
  Empty,
  Image,
  Input,
  InputNumber,
  Select,
  Tag,
} from "antd";
import Link from "next/link";
import { useParams, useRouter } from "next/navigation";
import { Children, use, useContext, useEffect, useState } from "react";
// import { FeederParams } from "@/app/feeder-params/[paramId]/page";
import { ApiContext } from "@/components/layouts/context-provider";
import { unwrap, useFn, useWebP } from "@/lib/api";
import { useApi } from "@/lib/use-api";
import { PickupParamsDescription } from "./pickup-params-description";
import { PickupParams } from "@/bindings";
import { CaptureArgsController } from "@/components/capture-args";

export default function ComponentPage() {
  const id = useParams().compid as string;
  const api = useContext(ApiContext);
  const router = useRouter();

  const { data: component } = useApi(api.db.compDefs.get, id);
  const { data: nozzles } = useApi(async () => {
    const ids = await api.db.nozzleDefs.ids.query().then(unwrap);
    return Promise.all(ids.map((id) => api.db.nozzleDefs.get.query(id).then(unwrap)));
  });

  const { src: imageSrc } = useWebP(component?.image);

  const [value, $value] = useState(component);
  useEffect(() => $value(component), [component]);

  const { run: submit, running: submitting } = useFn(async () => {
    if (!value || !component) return;

    await api.db.compDefs.set.mutate(component.id, { ...value, id: component.id }).then(unwrap);
  });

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
            className="w-xl"
            column={2}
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
                    value={value?.sizeZ}
                    onChange={(e) => $value({ ...value!, sizeZ: e ?? undefined })}
                    onPressEnter={submit}
                    className="w-full!"
                    suffix="mm"
                    size="small"
                  />
                ),
              },
              {
                label: "Allowed Nozzles",
                span: "filled",
                children: (
                  <Select
                    showSearch
                    size="small"
                    className="w-full"
                    mode="multiple"
                    placeholder="All nozzles"
                    value={value?.allowedNozzleIds ?? []}
                    allowClear
                    onChange={(v) => $value({ ...value!, allowedNozzleIds: v })}
                    onClear={() => $value({ ...value!, allowedNozzleIds: undefined })}
                    options={nozzles?.map((n) => ({
                      label: n.name,
                      value: n.id,
                    }))}
                  />
                ),
              },
              {
                label: "Custom Capture Parameters",
                children: (
                  <Checkbox checked={!!value?.capture_args} onChange={(e) => {
                    if (e.target.checked) {
                      $value({ ...value!, capture_args: { flash_middle: true, flash_inner: true, flash_outer: true, brightness_prec: 0.8} });  
                    } else {
                      $value({ ...value!, capture_args: undefined });
                    }}} />
                )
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
              ...(value?.capture_args ? [{
                "label": "Capture",
                children: (
                  <CaptureArgsController args={value?.capture_args} onChange={(e) => $value({...value!, capture_args: e})} />
                )
              }] : [])
            ]}
          />

          <Divider />

          <p className="opacity-50">{component.description}</p>

          <div className="flex justify-end">
            <Button onClick={submit} loading={submitting} type="primary">
              Submit
            </Button>
          </div>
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
            <PickupParamsDescription params={value?.feederParams!} onChange={(v: PickupParams) => {
              $value({...value!, feederParams: v ?? undefined })
            }} />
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
