# kata-clh-gpu-snp — encrypted GPU confidential containers

Requires confidential-containers-operator, Cloud Hypervisor with GPU passthrough, and SEV-SNP nodes.

```bash
kubectl apply -f deploy/confidential/kata-clh-gpu/runtime-classes.yaml
```

See `examples/confidential-kata-clh-gpu-snp.yaml`.
