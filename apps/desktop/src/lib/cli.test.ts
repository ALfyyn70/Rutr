// @ts-nocheck: dijalankan langsung oleh `node --test`, tanpa @types/node
import { test } from "node:test";
import assert from "node:assert/strict";
import { exec, exportRsc, parseLab, type Device } from "./cli.ts";

const router = (): Device => ({ id: 1, name: "R1", router: true, gateway: "", x: 0, y: 0, ifaces: [{ ip: "", prefix: 24 }] });

test("address dan route", () => {
  const d = router();
  assert.equal(exec(d, "/ip address add address=10.0.0.1/24 interface=ether1").out, "");
  assert.match(exec(d, "ip address print").out, /10\.0\.0\.1\/24\s+ether1/);
  assert.match(exec(d, "ip address add address=999.1.1.1/24 interface=ether1").out, /invalid/);
  exec(d, "/ip route add gateway=10.0.0.2");
  assert.match(exportRsc(d), /dst-address=0\.0\.0\.0\/0 gateway=10\.0\.0\.2/);
  exec(d, "/ip address remove 0");
  assert.equal(d.ifaces[0].ip, "");
  assert.equal(exec(d, "ping 10.0.0.2").ping, "10.0.0.2");
});

test("berkas lab divalidasi", () => {
  const lab = { version: 1, devices: [router()], cables: [] as unknown[] };
  assert.equal(parseLab(JSON.stringify(lab)).devices.length, 1);
  lab.cables = [{ a: { id: 1, port: 0 }, b: { id: 9, port: 0 } }];
  assert.throws(() => parseLab(JSON.stringify(lab)));
});
