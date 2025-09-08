"use client";

import { Avatar } from "antd";
import useMessage from "antd/es/message/useMessage";
import { useRouter } from "next/dist/client/components/navigation";
import React, { useContext } from "react";
import { DatabaseTable } from "@/components/db-table";
import { ImageEntryComp } from "@/components/image-ref-image";
import { ApiContext } from "@/components/layouts/context-provider";
import { unwrap } from "@/lib/api";
import { useApi } from "@/lib/use-api";

export default function NozzlesPage() {
  const router = useRouter();

  const [msg, ConsumeContext] = useMessage();
  const api = useContext(ApiContext);
  const { data: nozzles, reload } = useApi(async () => {
    const ids = await api.db.nozzleDefs.ids.query().then(unwrap);
    return Promise.all(ids.map((id) => api.db.nozzleDefs.get.query(id).then(unwrap)));
  });

  return (
    <div className="grid max-w-6xl mx-auto">
      {ConsumeContext}

      <DatabaseTable
        title="Nozzles"
        data={nozzles}
        className="w-4xl"
        onCreate={() => router.push("/nozzles/create")}
        onEdit={(id) => router.push(`/nozzles/${id}`)}
        columns={[
          {
            title: "",
            dataIndex: "image",
            render: (image) => <Avatar src={<ImageEntryComp entryId={image} />} />,
          },
          {
            title: "Name",
            dataIndex: "name",
          },
        ]}
      />
    </div>
  );
}
