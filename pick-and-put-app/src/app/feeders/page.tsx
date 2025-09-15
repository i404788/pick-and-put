"use client";

import { DeleteFilled } from "@ant-design/icons";
import { Button, Card, Popconfirm, Table } from "antd";
import { useRouter } from "next/navigation";
import type { Feeder } from "@/bindings";
import { unwrap, useApiContext, useFn } from "@/lib/api";
import { useApi } from "@/lib/use-api";

export default function feedersPage() {
  const router = useRouter();
  const api = useApiContext();
  const { data: feeders, reload } = useApi(async (): Promise<Feeder[]> => {
    return await api.db.feeders.getAll.query().then(unwrap);
  });

  const { run: remove, running: removing } = useFn(async (id: string) => {
    await api.db.feeders.remove.mutate(id).then(unwrap);
    await reload();
  });

  return (
    <Card
      className="w-2xl"
      title="Feeders"
      extra={<Button onClick={() => router.push(`/feeders/new`)}>Aanmaken</Button>}
    >
      <Table
        dataSource={feeders}
        columns={[
          {
            title: "Name",
            dataIndex: "name",
          },
          {
            title: "Position",
            render: (_, feeder) => {
              return `${feeder.origin.position.x},${feeder.origin.position.y},${feeder.origin.position.z}`
              // return `${total} (${feeder.slotCountX} x ${feeder.slotCountY})`;
            },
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
    </Card>
  );
}

