"use client";

import { CameraFilled } from "@ant-design/icons";
import { Button, Card, Empty, Image } from "antd";
import { useParams, useRouter } from "next/navigation";
import { useContext } from "react";
import { FeederParams } from "@/app/feeder-params/[paramId]/page";
import { ApiContext } from "@/components/layouts/context-provider";
import { unwrap, useFn, useWebP } from "@/lib/api";
import { useApi } from "@/lib/use-api";

export default function ComponentPage() {
  const id = useParams().compid as string;
  const api = useContext(ApiContext);
  const router = useRouter();

  const { data: component, reload } = useApi(api.db.components.get, id);
  const { src: imageSrc } = useWebP(component?.image);

  const { run: createParams, running: creating } = useFn(async () => {
    const id = self.crypto.randomUUID();
    await api.db.feederParams.put.mutate({ id }).then(unwrap);
    await api.db.components.put.mutate({ ...component!, feederParamId: id }).then(unwrap);

    await reload();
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
          <p>{component.description}</p>
        </Card>

        {component.feederParamId ? (
          <FeederParams id={component.feederParamId} />
        ) : (
          <Empty>
            <Button type="primary" loading={creating} onClick={createParams}>
              Create Now
            </Button>
          </Empty>
        )}
      </div>
    </div>
  );
}
