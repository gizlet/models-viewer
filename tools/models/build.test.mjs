import assert from 'node:assert/strict';
import test from 'node:test';
import { Document, NodeIO } from '@gltf-transform/core';
import { KHRMaterialsUnlit } from '@gltf-transform/extensions';
import { prepare, verifyGizlet } from './build.mjs';
import { MODELS, REVISIONS } from './sources.mjs';

const courier = MODELS.find((model) => model.id === 'courier');

test('Gizlet models pin the GLB, license, catalog and credits to one revision', () => {
  assert.match(REVISIONS.gizlet, /^[0-9a-f]{40}$/);
  const raw = `https://raw.githubusercontent.com/gizlet/models/${REVISIONS.gizlet}`;
  for (const id of ['shared-head', 'ribbon', 'courier', 'minnow', 'skipper', 'wing']) {
    const model = MODELS.find((entry) => entry.id === id);
    const dir = `${id === 'wing' ? 'props' : 'characters'}/${id}`;
    assert.equal(model.source.url, `${raw}/${dir}/model.glb`);
    assert.equal(model.page, `https://github.com/gizlet/models/tree/${REVISIONS.gizlet}/${dir}`);
    assert.equal(model.license.url, `${raw}/LICENSE`);
    assert.equal(model.license.catalog, `${raw}/catalog.json`);
    const people = ['courier', 'minnow', 'skipper'].includes(id);
    assert.deepEqual(model.license.authors, people ? ['Gizlet', 'VRoid Project / pixiv'] : ['Gizlet']);
  }
});

test('Gizlet requires CC0 at both levels and an unambiguous match for the original GLB', () => {
  const licenseHash = '05d9f1a0af61535887a399e161c9d14d1f898043b61d05fe4854ed8c6460179c';
  const sha256 = 'a'.repeat(64);
  const entry = { id: 'courier', glb: 'characters/courier/model.glb', license: 'CC0-1.0', sha256 };
  const check = (models, hash = licenseHash) => verifyGizlet(courier, { models, licenseHash: hash }, sha256);
  check([entry]);
  check([{ ...entry, sha256: { glb: sha256 } }]);
  assert.throws(() => check([entry], 'b'.repeat(64)), /complete CC0-1.0/);
  assert.throws(() => check({}), /models array/);
  assert.throws(() => check([]), /one catalog entry/);
  assert.throws(() => check([entry, entry]), /one catalog entry/);
  assert.throws(() => check([{ ...entry, id: 'other' }]), /one catalog entry/);
  assert.throws(() => check([{ ...entry, glb: 'other.glb' }]), /one catalog entry/);
  assert.throws(() => check([{ ...entry, license: 'CC-BY-4.0' }]), /catalog license/);
  assert.throws(() => check([{ ...entry, sha256: undefined }]), /SHA-256/);
  assert.throws(() => check([{ ...entry, sha256: { glb: 'b'.repeat(64), blend: sha256 } }]), /SHA-256/);
});

test('conversion preserves unlit colors, authored normals, two-sided materials and every clip', async () => {
  const doc = new Document();
  const buffer = doc.createBuffer();
  const accessor = (type, values) => doc.createAccessor().setType(type).setArray(new Float32Array(values)).setBuffer(buffer);
  const unlit = doc.createExtension(KHRMaterialsUnlit).setRequired(true);
  const material = doc.createMaterial().setDoubleSided(true).setExtension('KHR_materials_unlit', unlit.createUnlit());
  const colors = [1, 0, 0, 0, 1, 0, 0, 0, 1];
  const normals = [0, 0, 1, 0, 1, 0, 0, 0, 1];
  const primitive = doc.createPrimitive().setMaterial(material)
    .setAttribute('POSITION', accessor('VEC3', [0, 0, 0, 1, 0, 0, 0, 1, 0]))
    .setAttribute('NORMAL', accessor('VEC3', normals))
    .setAttribute('COLOR_0', accessor('VEC3', colors));
  const node = doc.createNode().setMesh(doc.createMesh().addPrimitive(primitive));
  doc.createScene().addChild(node);
  for (const name of ['Glide', 'On the pier']) {
    const sampler = doc.createAnimationSampler().setInput(accessor('SCALAR', [0, 1]))
      .setOutput(accessor('VEC3', [0, 0, 0, 1, 0, 0]));
    const channel = doc.createAnimationChannel().setTargetNode(node).setTargetPath('translation').setSampler(sampler);
    doc.createAnimation(name).addSampler(sampler).addChannel(channel);
  }
  const { glb, stats } = await prepare(courier, doc);
  const copy = await new NodeIO().registerExtensions([KHRMaterialsUnlit]).readBinary(glb);
  const root = copy.getRoot();
  const part = root.listMeshes()[0].listPrimitives()[0];
  assert.deepEqual([...part.getAttribute('NORMAL').getArray()], normals);
  assert.deepEqual([...part.getAttribute('COLOR_0').getArray()], colors);
  assert.ok(part.getMaterial().getDoubleSided());
  assert.ok(part.getMaterial().getExtension('KHR_materials_unlit'));
  assert.deepEqual(stats.animations, ['Glide', 'On the pier']);
  assert.deepEqual(root.listAnimations().map((clip) => clip.getName()), stats.animations);
});
