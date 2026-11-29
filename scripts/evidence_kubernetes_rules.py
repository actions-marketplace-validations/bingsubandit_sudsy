"""Verdicts of the kubeconform, kube-linter and kube-score findings over the Kubernetes corpus (docs/ai/design/kubernetes.md).

RULE {code: (needs, verdict, note)}: needs `line` (the object), `file` (several objects of the file), `table` (kind and apiVersion against a list), `schema` (the Kubernetes OpenAPI key shapes), `flow` (other files of the project);
verdict keep / taste / bug / env / artifact. A note starting with `*` marks a rule judged by name and message only. Per-file runs: a check that reads other objects of the project (a Service with no Deployment) is `env`.
"""

RULE = {
    "kubeconform:schema-missing": (
        "table",
        "keep",
        "kind and apiVersion not in the default schema folder (1,481 files); -ignore-missing-schemas appears in 36% of the workflow count; CRD kinds need a catalog",
    ),
    "kubeconform:required": (
        "schema",
        "keep",
        "76 of 86 schema findings are strategic-merge patches and partial stubs (a patch is a partial manifest; kustomization.yaml says which), the rest are real type and required errors",
    ),
    "kubeconform:other": ("schema", "keep", "same family as required"),
    "kubeconform:parse-error": (
        "file",
        "keep",
        "invalid YAML (a placeholder in a value); a syntax error Sudsy reports already",
    ),
    "kubeconform:tool-failure": ("file", "artifact", "no output"),
    "kube-linter:no-read-only-root-fs": ("line", "keep", "*"),
    "kube-linter:run-as-non-root": ("line", "keep", "*"),
    "kube-linter:unset-memory-requirements": ("line", "keep", "*"),
    "kube-linter:unset-cpu-requirements": ("line", "keep", "*"),
    "kube-linter:latest-tag": ("line", "keep", "*"),
    "kube-linter:mismatching-selector": ("line", "keep", "*"),
    "kube-linter:no-extensions-v1beta": ("line", "keep", "*"),
    "kube-linter:liveness-port": ("line", "keep", "*"),
    "kube-linter:readiness-port": ("line", "keep", "*"),
    "kube-linter:startup-port": ("line", "keep", "*"),
    "kube-linter:drop-net-raw-capability": ("line", "keep", "*"),
    "kube-linter:privilege-escalation-container": ("line", "keep", "*"),
    "kube-linter:host-network": ("line", "keep", "*"),
    "kube-linter:env-var-secret": ("line", "keep", "*"),
    "kube-linter:privileged-container": ("line", "keep", "*"),
    "kube-linter:deprecated-service-account-field": ("line", "keep", "*"),
    "kube-linter:sensitive-host-mounts": ("line", "keep", "*"),
    "kube-linter:host-pid": ("line", "keep", "*"),
    "kube-linter:host-ipc": ("line", "keep", "*"),
    "kube-linter:docker-sock": ("line", "keep", "*"),
    "kube-linter:duplicate-env-var": ("line", "keep", "*"),
    "kube-linter:no-anti-affinity": ("line", "taste", "*convention"),
    "kube-linter:job-ttl-seconds-after-finished": ("line", "taste", "*convention"),
    "kube-linter:pdb-unhealthy-pod-eviction-policy": ("line", "taste", "*convention"),
    "kube-linter:dangling-service": (
        "flow",
        "env",
        "reads other objects of the project: a per-file run reports it for every Service or serviceAccount defined in another file",
    ),
    "kube-linter:non-existent-service-account": (
        "flow",
        "env",
        "reads other objects of the project: a per-file run reports it for every Service or serviceAccount defined in another file",
    ),
    "kube-linter:tool-failure": ("file", "artifact", "no valid objects (invalid YAML)"),
    "kube-score:container-resources": ("line", "keep", "*"),
    "kube-score:container-image-tag": ("line", "keep", "*"),
    "kube-score:container-security-context-readonlyrootfilesystem": (
        "line",
        "keep",
        "*",
    ),
    "kube-score:container-security-context-privileged": ("line", "keep", "*"),
    "kube-score:pod-probes": ("line", "keep", "*"),
    "kube-score:pod-probes-identical": ("line", "keep", "*"),
    "kube-score:stable-version": ("line", "keep", "*"),
    "kube-score:statefulset-has-servicename": ("line", "keep", "*"),
    "kube-score:horizontalpodautoscaler-replicas": ("line", "keep", "*"),
    "kube-score:environment-variable-key-duplication": ("line", "keep", "*"),
    "kube-score:deployment-pod-selector-labels-match-template-metadata-labels": (
        "line",
        "keep",
        "*",
    ),
    "kube-score:container-image-pull-policy": (
        "line",
        "taste",
        "*convention (replicas below 2, pull policy Always, user and group above 10000, storage limits)",
    ),
    "kube-score:container-ephemeral-storage-request-and-limit": (
        "line",
        "taste",
        "*convention (replicas below 2, pull policy Always, user and group above 10000, storage limits)",
    ),
    "kube-score:container-security-context-user-group-id": (
        "line",
        "taste",
        "*convention (replicas below 2, pull policy Always, user and group above 10000, storage limits)",
    ),
    "kube-score:deployment-replicas": (
        "line",
        "taste",
        "*convention (replicas below 2, pull policy Always, user and group above 10000, storage limits)",
    ),
    "kube-score:deployment-has-host-podantiaffinity": (
        "line",
        "taste",
        "*convention (replicas below 2, pull policy Always, user and group above 10000, storage limits)",
    ),
    "kube-score:statefulset-has-host-podantiaffinity": (
        "line",
        "taste",
        "*convention (replicas below 2, pull policy Always, user and group above 10000, storage limits)",
    ),
    "kube-score:service-type": (
        "line",
        "taste",
        "*convention (replicas below 2, pull policy Always, user and group above 10000, storage limits)",
    ),
    "kube-score:cronjob-has-deadline": (
        "line",
        "taste",
        "*convention (replicas below 2, pull policy Always, user and group above 10000, storage limits)",
    ),
    "kube-score:deployment-strategy": (
        "line",
        "taste",
        "*convention (replicas below 2, pull policy Always, user and group above 10000, storage limits)",
    ),
    "kube-score:pod-networkpolicy": (
        "flow",
        "env",
        "reads other objects of the project (NetworkPolicy, PodDisruptionBudget, target Pod)",
    ),
    "kube-score:service-targets-pod": (
        "flow",
        "env",
        "reads other objects of the project (NetworkPolicy, PodDisruptionBudget, target Pod)",
    ),
    "kube-score:networkpolicy-targets-pod": (
        "flow",
        "env",
        "reads other objects of the project (NetworkPolicy, PodDisruptionBudget, target Pod)",
    ),
    "kube-score:ingress-targets-service": (
        "flow",
        "env",
        "reads other objects of the project (NetworkPolicy, PodDisruptionBudget, target Pod)",
    ),
    "kube-score:deployment-has-poddisruptionbudget": (
        "flow",
        "env",
        "reads other objects of the project (NetworkPolicy, PodDisruptionBudget, target Pod)",
    ),
    "kube-score:statefulset-has-poddisruptionbudget": (
        "flow",
        "env",
        "reads other objects of the project (NetworkPolicy, PodDisruptionBudget, target Pod)",
    ),
    "kube-score:horizontalpodautoscaler-has-target": (
        "flow",
        "env",
        "reads other objects of the project (NetworkPolicy, PodDisruptionBudget, target Pod)",
    ),
    "kube-score:deployment-targeted-by-hpa-does-not-have-replicas-configured": (
        "flow",
        "env",
        "reads other objects of the project (NetworkPolicy, PodDisruptionBudget, target Pod)",
    ),
    "kube-score:tool-failure": (
        "file",
        "artifact",
        "its own YAML or struct parser rejects the file (invalid YAML, a string where an int is wanted)",
    ),
}
FAMILY = {
    c: (
        "kind-table rule"
        if c == "kubeconform:schema-missing"
        else "key-shape table (schema)"
    )
    for c in RULE
    if c.startswith("kubeconform:")
}
