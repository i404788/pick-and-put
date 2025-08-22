"use client";

import { Tag } from "antd";
import useMessage from "antd/es/message/useMessage";
import { useRouter } from "next/navigation";
import React, { useContext } from "react";
import { DatabaseTable } from "@/components/db-table";
import { ApiContext } from "@/components/layouts/context-provider";
import { unwrap } from "@/lib/api";
import { useApi } from "@/lib/use-api";

export default function ComponentsPage() {
  const router = useRouter();
  const [msg, Ctx] = useMessage();
  const api = useContext(ApiContext);
  const { data: components, reload } = useApi(async () => {
    const ids = await api.db.compDefs.ids.query().then(unwrap);
    return Promise.all(ids.map((id) => api.db.compDefs.get.query(id).then(unwrap)));
  });

  return (
    <div>
      {Ctx}

      <DatabaseTable
        title="Components"
        data={components}
        className="w-4xl"
        onEdit={(id) => router.push(`/components/${id}`)}
        columns={[
          {
            title: "Name",
            dataIndex: "name",
            key: "name",
          },
          {
            title: "Values",
            dataIndex: "values",
            width: "30%",
            render: (_, comp) => (
              <div className="flex gap-1 flex-wrap">
                {comp.values.map((value) => (
                  <Tag className="m-0! text-xs!" key={value}>
                    {value}
                  </Tag>
                ))}
              </div>
            ),
          },
          {
            title: "Pickup Params",
            dataIndex: "feederParamsId",
            align: "center",
            render: (_, comp) => (
              <div className="flex gap-1 flex-wrap justify-center">
                {comp.feederParams && <Tag className="m-0! text-xs!">Feeder</Tag>}
                {comp.trayParams && <Tag className="m-0! text-xs!">Tray</Tag>}
              </div>
            ),
          },
        ]}
      />
    </div>
  );
}
