"use client";

import { DeleteFilled } from "@ant-design/icons";
import { Button, Card, Popconfirm, Spin, Table } from "antd";
import { useRouter } from "next/navigation";
import type { Tray } from "@/bindings";
import { unwrap, useApiContext, useFn } from "@/lib/api";
import { useApi } from "@/lib/use-api";
import { ulid } from 'ulid'
import { DatabaseTable } from "@/components/db-table";
import * as R from "remeda";

export default function TraysPage() {
  const router = useRouter();
  const api = useApiContext();
  const $router = useRouter()

  const { data: trays, reload } = useApi(api.db.trays.getAll);

  const { run: remove, running: removing } = useFn(async (id: string) => {
    await api.db.trays.remove.mutate(id).then(unwrap);
    await reload();
  });

  const { run: createTray, running: creatingTray } = useFn(async () => {
    const id = ulid();
    await api.db.trays.set.mutate(id, {
      id,
      name: 'New Tray',
      slotCountX: 1,
      slotCountY: 1,
      slotDeltaX: 0,
      slotDeltaY: 0,
      offsetZ: 0,
    }).then(unwrap);

    $router.push(`/trays/${id}`)
  });

  if (!trays) {
    return <Spin fullscreen />
  }

  return (
    <div className="max-w-2xl mx-auto">
      <DatabaseTable
        title="Tray parameters"
        data={R.pipe(trays, R.sortBy(R.prop('name')))}
        onCreate={createTray}
        onEdit={(id) => router.push(`/trays/${id}`)}
        columns={[
          {
            title: "Name",
            dataIndex: "name",
          },
          {
            title: "Namespace",
            dataIndex: "namespace",
          },
        ]}
      />
    </div>
  );
}
