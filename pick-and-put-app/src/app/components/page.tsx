"use client";

import { SearchOutlined } from "@ant-design/icons";
import { Input, Tag } from "antd";
import { useRouter } from "next/navigation";
import { useContext, useState } from "react";
import { DatabaseTable } from "@/components/db-table";
import { ApiContext } from "@/components/layouts/context-provider";
import { useApi } from "@/lib/use-api";

export default function ComponentsPage() {
  const router = useRouter();
  const api = useContext(ApiContext);

  const { data: components } = useApi(api.db.compDefs.getAll);

  const [query, $query] = useState("");

  const filtered = components?.filter((c) =>
    c.name.toLowerCase().includes(query.toLowerCase().trim()),
  );

  return (
    <div className="max-w-5xl mx-auto grid gap-4">
      <Input
        autoFocus
        value={query}
        onChange={(e) => $query(e.target.value)}
        prefix={<SearchOutlined />}
      />

      <DatabaseTable
        title="Components"
        data={filtered}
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
          {
            title: "Nozzles",
            dataIndex: "allowedNozzleIds",
            align: "center",
            render: (_, comp) => (
              <div className="flex gap-1 flex-wrap justify-center">
                {comp.allowedNozzleIds?.map((id) => (
                  <Tag className="m-0! text-xs!" key={id}>
                    {id}
                  </Tag>
                )) ?? <Tag className="m-0! text-xs!">Any</Tag>}
              </div>
            ),
          },
        ]}
      />
    </div>
  );
}
