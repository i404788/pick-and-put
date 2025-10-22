"use client";

import { DeleteFilled } from "@ant-design/icons";
import { Button, Card, Popconfirm, Table } from "antd";
import { useRouter } from "next/navigation";
import type { Feeder } from "@/bindings";
import { unwrap, useApiContext, useFn } from "@/lib/api";
import { useApi } from "@/lib/use-api";
import { DatabaseTable } from "@/components/db-table";
import * as R from "remeda";

export default function feedersPage() {
  const router = useRouter();
  const api = useApiContext();
  const { data: feeders, reload } = useApi(api.db.feeders.getAll);

  const { run: remove, running: removing } = useFn(async (id: string) => {
    await api.db.feeders.remove.mutate(id).then(unwrap);
    await reload();
  });

  return (
    <DatabaseTable
      title="Feeders"
      data={R.pipe(feeders ?? [], R.sortBy(R.prop('name')))}
      columns={[
        {
          title: "Name",
          dataIndex: "name",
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
  );
}

