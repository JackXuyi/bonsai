# fatfish-3d 投放

把定制交付的 **`model.glb`** 放在本目录（与 `NOTICE.md` 同级）。

| 项 | 值 |
|---|---|
| 运行时 URL | `/live3d/fatfish-3d/model.glb` |
| 清单权威 | `frontend/src/components/face/model3d/manifest.ts` |
| 外发 brief | `docs/zh/brief-fatfish-3d/v1/index.md` |
| 缺文件 | Live / Bake 自动占位，不白屏 |
| 大文件 | Git LFS（`.gitattributes`）；PR 写包体 |

## 入库检查清单

1. [ ] `model.glb` 已放入本目录（LFS tracked）  
2. [ ] `NOTICE.md` 定制合同摘要已填  
3. [ ] Hit：`HitHead` / `HitFace` / `HitBody`  
4. [ ] 头节点：`Head`（或改 manifest 一处）  
5. [ ] Clips：至少 `idle` / `poke` / `pat`  
6. [ ] Morph 覆盖七态（或可接受的 clip 等价）  
7. [ ] 真机：舞台 `data-asset="glb"`；Bake 头像跟 Live 同一只  
8. [ ] 包体 ≤ ~8 MB 或发版策略已说明  

完成后勾 [`spec-p3-brand-glb`](../../../../docs/zh/specs/persona-3d/spec-p3-brand-glb.md) 真机项。
