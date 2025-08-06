"use client";

import { DeleteFilled } from "@ant-design/icons";
import { Button, Card, Popconfirm, Table } from "antd";
import { useRouter } from "next/navigation";
import { useContext } from "react";
import type { ProgramDef, Tray } from "@/bindings";
import { DatabaseTable } from "@/components/db-table";
import { ApiContext } from "@/components/layouts/context-provider";
import { unwrap, useFn } from "@/lib/api";
import { useApi } from "@/lib/use-api";

export default function ProgramsPage() {
  const router = useRouter();
  const api = useContext(ApiContext);
  const { data: programDefs, reload } = useApi(async (): Promise<ProgramDef[]> => {
    const ids = await api.db.programDefs.ids.query().then(unwrap);
    const list = ids.map((id) => api.db.programDefs.get.query(id).then(unwrap));
    return Promise.all(list);
  });

  const { run: onRemove, running: removing } = useFn(async (id: string) => {
    await api.db.programDefs.remove.mutate(id).then(unwrap);
    await reload();
  });

  return (
    <DatabaseTable
      title="Program definitions"
      uploadForCreate
      data={programDefs}
      onEdit={(id: string) => router.push(`/programs/${id}`)}
      onCreate={() => router.push(`/programs/upload`)}
      onRemove={onRemove}
      removing={removing}
      columns={[
        {
          title: "Name",
          dataIndex: "name",
        },
        {
          title: "Description",
          dataIndex: "description",
        },
      ]}
    />
  );
}
