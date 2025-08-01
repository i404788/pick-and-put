"use client";

import { Button, Card, Table } from "antd";
import { useRouter } from "next/navigation";
import { useContext } from "react";
import type { Tray } from "@/bindings";
import { ApiContext } from "@/components/layouts/context-provider";
import { unwrap, useApi } from "@/lib/api";

export default function TraysPage() {
  const router = useRouter();
  const api = useContext(ApiContext);
  const { data: trays } = useApi(async (): Promise<Tray[]> => {
    const ids = await api.db_tray_list_ids.query().then(unwrap);
    const list = ids.map((id) => api.db_tray_get.query(id).then(unwrap));
    return Promise.all(list);
  });

  return (
    <Card
      className="w-2xl"
      title="Trays"
      extra={<Button onClick={() => router.push(`/trays/new`)}>Aanmaken</Button>}
    >
      <Table
        dataSource={trays}
        columns={[
          {
            title: "Name",
            dataIndex: "name",
          },
          {
            title: "Size",
            render: (_, tray) => {
              const total = tray.slotCountX * tray.slotCountY;
              return `${total} (${tray.slotCountX} x ${tray.slotCountY})`;
            },
          },
          {
            width: 100,
            dataIndex: "id",
            render: (id) => (
              <Button key="calib" type="link" onClick={() => router.push(`/trays/${id}`)}>
                Calibrate
              </Button>
            ),
          },
        ]}
      ></Table>
    </Card>
  );
}
