"use client";

import { UploadOutlined } from "@ant-design/icons";
import { Card, type UploadProps } from "antd";
import useMessage from "antd/es/message/useMessage";
import Dragger from "antd/es/upload/Dragger";
import { useState } from "react";
import { findBoundingRect, GrayImageWasm } from "@/pnp-lib/pick_and_put_lib";

export default function Hello() {
  const [$msg, Context] = useMessage();
  const [image, $image] = useState<string>();

  const props: UploadProps = {
    name: "file",
    accept: ".webp",

    async action(file) {
      try {
        console.log("Processing file:", file);
        const buff = await file.arrayBuffer();
        const u8a = new Uint8Array(buff);
        const wasmImage = GrayImageWasm.fromWebp(u8a);
        const rect = findBoundingRect(wasmImage);
        if (!rect) {
          $msg.error("No bounding rectangle found in the image.");
          return "";
        }

        wasmImage.drawAngledRect(rect);
        const webpData = wasmImage.toWebp();
        const blob = new Blob([webpData], { type: "image/webp" });
        const url = URL.createObjectURL(blob);
        $image(url);

        console.log("Bounding box:", rect);

        return "";
      } catch (error) {
        console.error("Error processing file:", error);
        $msg.error(`Error processing file: ${error}`);
        throw error;
      }
    },
  };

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

      {image && (
        <Card className="max-w-6xl flex-1 mt-4">
          <img src={image} alt="Processed Image" className="w-full h-auto" />
        </Card>
      )}
    </div>
  );
}
