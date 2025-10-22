"use client";

import { DeleteFilled } from "@ant-design/icons";
import { Button, Card, Modal, Popconfirm, Table } from "antd";
import { useRouter } from "next/navigation";
import type { Feeder } from "@/bindings";
import { unwrap, useApiContext, useFn } from "@/lib/api";
import { useApi } from "@/lib/use-api";
import { DatabaseTable } from "@/components/db-table";
import * as R from "remeda";
import { useState } from "react";
import { SimpleInput } from "@/components/input";
import { usePartialState } from "@/lib/use-partial-state";
import { ulid } from "ulid";

export default function feedersPage() {
  const router = useRouter();
  const api = useApiContext();
  const { data: feeders, reload } = useApi(api.db.feeders.getAll);

  const { run: remove, running: removing } = useFn(async (id: string) => {
    await api.db.feeders.remove.mutate(id).then(unwrap);
    await reload();
  });

  const { value: tray, update: $tray } = usePartialState<Feeder>()
  const startTray = () => $tray({
    id: ulid(),
    name: '',
    namespace: 'Tray',
    origin: { c: 0, position: { x: 0, y: 0, z: 0 } }
  })

  return (
    <div className="max-w-2xl mx-auto grid gap-4">
      <Card size='small' className="flex justify-end">
        <Button onClick={() => router.push(`/feeders/setup-tray`)}>Setup Tray</Button>
      </Card>
      <DatabaseTable
        title="Feeders"
        data={R.pipe(feeders ?? [], R.sortBy(R.prop('name')))}
        columns={[
          {
            title: "Name",
            dataIndex: "name",
          },
          {
            title: "Namespace",
            dataIndex: "namespace",
          },
          {
            width: 100,
            dataIndex: "id",
            render: (id) => (
              <div className="flex">
                <Button key="calib" type="link" onClick={() => router.push(`/feeders/${id}`)}>
                  Calibrate
                </Button>
                <Popconfirm
                  title="Delete this feeder"
                  description="Are you sure you want to delete this feeder?"
                  onConfirm={() => remove(id)}
                  cancelText="No"
                  okText="Yes"
                >
                  <Button
                    key="remove"
                    type="link"
                    danger
                    loading={removing}
                    icon={<DeleteFilled />}
                  />
                </Popconfirm>
              </div>
            ),
          },
        ]}
      />
    </div >
  );
}

