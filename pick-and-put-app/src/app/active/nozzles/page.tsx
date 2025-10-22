"use client";
import Icon, { CloseOutlined } from "@ant-design/icons";
import { Avatar, Button, Card, Form, Input, Modal, Select } from "antd";
import { Meta } from "antd/es/list/Item";
import { useState } from "react";
import { NozzleDef } from "@/bindings";
import { FullscreenLoading } from "@/components/fullscreen-loading";
import { ImageEntryComp } from "@/components/image-ref-image";
import { unwrap, useApiContext, useFn } from "@/lib/api";
import { NOZZLE_AMOUNT, repeat } from "@/lib/nozzles";
import { useApi } from "@/lib/use-api";
import { ActiveNozzleCard } from "./active-nozzle-card";

export default function NozzlesApp() {
  const api = useApiContext();
  const [creating, $creating] = useState<number>();

  const { data: attached, ...$attached } = useApi(api.nozzle.getAttached);
  const { data: nozzles, ...$nozzles } = useApi(api.db.nozzleDefs.getAll);

  const reload = () => Promise.all([$attached.reload(), $nozzles.reload()]);

  if ($attached.loading || $nozzles.loading) {
    return <FullscreenLoading />;
  }

  return (
    <div className="max-w-8xl mx-auto">
      <div className="grid grid-cols-8 gap-4">
        {repeat(NOZZLE_AMOUNT).map((nozzleId) => (
          <ActiveNozzleCard
            key={nozzleId}
            nozzles={nozzles}
            nozzleId={nozzleId}
            attached={attached?.[nozzleId]}
            onCreate={() => $creating(nozzleId)}
            reload={reload}
          />
        ))}
      </div>

      <Modal
        open={!!creating}
        title="Create Nozzle"
        footer={null}
        onCancel={() => $creating(undefined)}
      >
        <CreateNozzle
          key={creating}
          nozzleId={creating}
          onCreated={async (id) => {
            await api.nozzle.setAttached.mutate(creating!, id).then(unwrap);
            $creating(undefined);
            await reload();
          }}
        />
      </Modal>
    </div>
  );
}



function CreateNozzle(props: { nozzleId?: number; onCreated: (id: string) => void }) {
  const api = useApiContext();

  interface CreateNozzle {
    name: string;
    nozzleId: number;
  }

  const { run: submit } = useFn(async (args: CreateNozzle) => {
    if (props.nozzleId) args.nozzleId ??= props.nozzleId;

    const image = await api.camera.captureNozzle
      .query(args.nozzleId, "Front", { brightness_prec: 0.5 })
      .then(unwrap);

    const nozzleId = await api.db.nozzleDefs.insert_ulid
      .mutate({
        id: crypto.randomUUID(),
        name: args.name,
        image: image.id,
      })
      .then(unwrap);

    props.onCreated(nozzleId);
  });

  return (
    <Form<CreateNozzle> layout="vertical" onFinish={submit}>
      <Form.Item<CreateNozzle> label="Name" name="name">
        <Input />
      </Form.Item>
      <Form.Item<CreateNozzle> label="Currently on nozzle" name="nozzleId">
        <Select
          showSearch
          defaultValue={props.nozzleId}
          options={repeat(NOZZLE_AMOUNT).map((nr) => ({
            label: `Nozzle ${nr}`,
            value: nr,
          }))}
        />
      </Form.Item>

      <Form.Item label={null}>
        <Button type="primary" htmlType="submit">
          Submit
        </Button>
      </Form.Item>
    </Form>
  );
}
