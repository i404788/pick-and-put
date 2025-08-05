import { DeleteFilled, EditFilled, PlusOutlined, UploadOutlined } from "@ant-design/icons";
import { Button, Card, Popconfirm, Table } from "antd";
import type { ColumnsType } from "antd/es/table";

interface DatabaseTableProps<T = unknown> {
  title: string;
  data: T[] | undefined;
  columns: ColumnsType<T>;

  onRemove?: (id: string) => void;
  removing?: boolean;

  onEdit?: (id: string) => void;
  onCreate?: () => void;
  uploadForCreate?: boolean;
}

export function DatabaseTable<T>(props: DatabaseTableProps<T>) {
  return (
    <Card
      title={props.title}
      className="w-2xl"
      extra={
        props.uploadForCreate ? (
          <Button onClick={() => props.onCreate?.()} icon={<UploadOutlined />}>
            Upload
          </Button>
        ) : (
          <Button onClick={() => props.onCreate?.()} icon={<PlusOutlined />}>
            Create
          </Button>
        )
      }
    >
      <Table
        dataSource={props.data}
        columns={[
          ...props.columns,

          {
            width: 100,
            dataIndex: "id",
            render: (id) => (
              <div className="flex">
                <Button
                  key="edit"
                  type="link"
                  onClick={() => props.onEdit?.(id)}
                  icon={<EditFilled />}
                />

                <Popconfirm
                  title="Are you sure?"
                  description="Are you sure you want to delete the entry?"
                  onConfirm={() => props.onRemove?.(id)}
                  cancelText="No"
                  okText="Yes"
                >
                  <Button
                    key="remove"
                    type="link"
                    danger
                    loading={props.removing}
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
