"use client";

import { UploadOutlined } from "@ant-design/icons";
import { Card, UploadProps } from "antd";
import useMessage from "antd/es/message/useMessage";
import Dragger from "antd/es/upload/Dragger";
import { use, useState } from "react";
import { ProgramDef } from "@/bindings";
import { KicadPcbFile } from "@/pnp-lib/pick_and_put_lib";

export default function ProgramsPage() {
  const [$msg, Context] = useMessage();
  const [program, $program] = useState<ProgramDef>();

  const props: UploadProps = {
    name: "file",
    accept: ".kicad_pcb",

    async action(file) {
      try {
        console.log("Processing file:", file);
        const buff = await file.arrayBuffer();
        const u8a = new Uint8Array(buff);
        const kicad = new KicadPcbFile(file.name, u8a);

        if (!kicad) {
          $msg.error("Invalid Kicad PCB file");
          return "";
        }

        return "";
      } catch (error) {
        console.error("Error processing file:", error);
        $msg.error(`Error processing file: ${error}`);
        throw error;
      }
    },
  };

  if (!program) {
    return (
      <div className="flex justify-center">
        {Context}
        <Card className="max-w-6xl flex-1" title="Create Components">
          <div className="max-w-xl mx-auto aspect-video">
            <Dragger {...props}>
              <p className="ant-upload-drag-icon">
                <UploadOutlined />
              </p>
              <p className="ant-upload-text">
                Click or drag file to this area to upload your Kicad PCB file
              </p>
            </Dragger>
          </div>
        </Card>
      </div>
    );
  }

  return <div>hse</div>;
}
