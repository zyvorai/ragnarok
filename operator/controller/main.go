// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

// Minimal reconciler for RagnarokInstance CRDs.
// Ensures a ragnarok-backend Deployment exists in the instance namespace.
package main

import (
	"context"
	"encoding/json"
	"fmt"
	"log"
	"os"
	"time"

	appsv1 "k8s.io/api/apps/v1"
	corev1 "k8s.io/api/core/v1"
	networkingv1 "k8s.io/api/networking/v1"
	apierrors "k8s.io/apimachinery/pkg/api/errors"
	metav1 "k8s.io/apimachinery/pkg/apis/meta/v1"
	"k8s.io/apimachinery/pkg/apis/meta/v1/unstructured"
	"k8s.io/apimachinery/pkg/types"
	"k8s.io/apimachinery/pkg/util/intstr"
	"k8s.io/apimachinery/pkg/runtime/schema"
	"k8s.io/client-go/dynamic"
	"k8s.io/client-go/kubernetes"
	"k8s.io/client-go/rest"
	"k8s.io/client-go/tools/clientcmd"
	"k8s.io/client-go/tools/leaderelection"
	"k8s.io/client-go/tools/leaderelection/resourcelock"
)

var riGVR = schema.GroupVersionResource{
	Group:    "ragnarok.io",
	Version:  "v1alpha1",
	Resource: "ragnarokinstances",
}

var runtimePoolGVR = schema.GroupVersionResource{
	Group:    "ragnarok.io",
	Version:  "v1alpha1",
	Resource: "runtimepools",
}

func main() {
	interval := 30 * time.Second
	if v := os.Getenv("RECONCILE_INTERVAL"); v != "" {
		if d, err := time.ParseDuration(v); err == nil {
			interval = d
		}
	}

	cfg, err := restConfig()
	if err != nil {
		log.Fatalf("config: %v", err)
	}

	dyn, err := dynamic.NewForConfig(cfg)
	if err != nil {
		log.Fatalf("dynamic client: %v", err)
	}
	kube, err := kubernetes.NewForConfig(cfg)
	if err != nil {
		log.Fatalf("kubernetes client: %v", err)
	}

	defaultImage := envOr("RAGNAROK_IMAGE", "ghcr.io/ssahani/ragnarok-backend:0.4.0")
	defaultFrontend := envOr("RAGNAROK_FRONTEND_IMAGE", "ghcr.io/ssahani/ragnarok-frontend:0.4.0")
	leaderElect := envOr("LEADER_ELECT", "true") != "false"
	log.Printf("ragnarok operator started (interval=%s, backend=%s, frontend=%s, leaderElect=%v)", interval, defaultImage, defaultFrontend, leaderElect)

	runLoop := func(ctx context.Context) {
		for {
			select {
			case <-ctx.Done():
				return
			default:
				if err := reconcileAll(ctx, dyn, kube, defaultImage, defaultFrontend); err != nil {
					log.Printf("reconcile error: %v", err)
				}
				if err := reconcileRuntimePools(ctx, dyn, kube); err != nil {
					log.Printf("runtime pool reconcile: %v", err)
				}
				time.Sleep(interval)
			}
		}
	}

	if !leaderElect {
		runLoop(context.Background())
		return
	}

	lockNS := envOr("POD_NAMESPACE", "ragnarok")
	identity, _ := os.Hostname()
	rl, err := resourcelock.New(
		resourcelock.LeasesResourceLock,
		lockNS,
		"ragnarok-operator-leader",
		kube.CoreV1(),
		kube.CoordinationV1(),
		resourcelock.ResourceLockConfig{Identity: identity},
	)
	if err != nil {
		log.Fatalf("leader election lock: %v", err)
	}

	ctx, cancel := context.WithCancel(context.Background())
	defer cancel()

	leaderelection.RunOrDie(ctx, leaderelection.LeaderElectionConfig{
		Lock:            rl,
		ReleaseOnCancel: true,
		LeaseDuration:   15 * time.Second,
		RenewDeadline:   10 * time.Second,
		RetryPeriod:     2 * time.Second,
		Callbacks: leaderelection.LeaderCallbacks{
			OnStartedLeading: runLoop,
			OnStoppedLeading: func() {
				log.Printf("lost leader election — stopping reconciler")
			},
		},
	})
}

func restConfig() (*rest.Config, error) {
	if cfg, err := rest.InClusterConfig(); err == nil {
		return cfg, nil
	}
	kubeconfig := os.Getenv("KUBECONFIG")
	if kubeconfig == "" {
		if home, _ := os.UserHomeDir(); home != "" {
			kubeconfig = home + "/.kube/config"
		}
	}
	return clientcmd.BuildConfigFromFlags("", kubeconfig)
}

func envOr(key, def string) string {
	if v := os.Getenv(key); v != "" {
		return v
	}
	return def
}

func reconcileAll(ctx context.Context, dyn dynamic.Interface, kube kubernetes.Interface, defaultImage, defaultFrontend string) error {
	list, err := dyn.Resource(riGVR).Namespace("").List(ctx, metav1.ListOptions{})
	if err != nil {
		return fmt.Errorf("list RagnarokInstance: %w", err)
	}
	for _, item := range list.Items {
		if err := reconcileOne(ctx, dyn, kube, &item, defaultImage, defaultFrontend); err != nil {
			log.Printf("reconcile %s/%s: %v", item.GetNamespace(), item.GetName(), err)
		}
	}
	return nil
}

func reconcileOne(ctx context.Context, dyn dynamic.Interface, kube kubernetes.Interface, inst *unstructured.Unstructured, defaultImage, defaultFrontend string) error {
	ns := inst.GetNamespace()
	name := inst.GetName()
	deployName := "ragnarok-" + name
	uiDeployName := deployName + "-ui"

	image, _, _ := unstructured.NestedString(inst.Object, "spec", "image")
	if image == "" {
		image = defaultImage
	}
	frontendImage, _, _ := unstructured.NestedString(inst.Object, "spec", "frontendImage")
	if frontendImage == "" {
		frontendImage = defaultFrontend
	}
	databaseURL, _, _ := unstructured.NestedString(inst.Object, "spec", "databaseUrl")
	jwtSecret, _, _ := unstructured.NestedString(inst.Object, "spec", "jwtSecret")

	dbSecret, err := ensureDatabaseSecret(ctx, kube, ns, deployName, databaseURL)
	if err != nil {
		return updateInstanceStatus(ctx, dyn, inst, "Error", err.Error(), false, false)
	}
	jwtSecretName, err := ensureJwtSecret(ctx, kube, ns, deployName, jwtSecret)
	if err != nil {
		return updateInstanceStatus(ctx, dyn, inst, "Error", err.Error(), false, false)
	}
	backendEnv := backendContainerEnv(dbSecret, jwtSecretName)

	if err := ensureBackendDeployment(ctx, kube, ns, name, deployName, image, backendEnv); err != nil {
		return updateInstanceStatus(ctx, dyn, inst, "Error", err.Error(), false, false)
	}
	if err := ensureFrontendDeployment(ctx, kube, ns, name, uiDeployName, frontendImage); err != nil {
		return updateInstanceStatus(ctx, dyn, inst, "Error", err.Error(), false, false)
	}
	if err := ensureService(ctx, kube, ns, name, deployName); err != nil {
		return updateInstanceStatus(ctx, dyn, inst, "Error", err.Error(), false, false)
	}
	if err := ensureFrontendService(ctx, kube, ns, name, uiDeployName); err != nil {
		return updateInstanceStatus(ctx, dyn, inst, "Error", err.Error(), false, false)
	}
	if err := ensureIngress(ctx, kube, inst, ns, name, deployName); err != nil {
		return updateInstanceStatus(ctx, dyn, inst, "Error", err.Error(), false, false)
	}

	backendReady, backendMsg := deploymentReady(ctx, kube, ns, deployName)
	frontendReady, frontendMsg := deploymentReady(ctx, kube, ns, uiDeployName)
	phase := "Ready"
	msg := "Backend and frontend reconciled"
	if !backendReady || !frontendReady {
		phase = "Degraded"
		msg = fmt.Sprintf("backend: %s; frontend: %s", backendMsg, frontendMsg)
	}
	return updateInstanceStatus(ctx, dyn, inst, phase, msg, backendReady, frontendReady)
}

func ensureBackendDeployment(ctx context.Context, kube kubernetes.Interface, ns, instance, deployName, image string, env []corev1.EnvVar) error {
	labels := map[string]string{
		"app":                          "ragnarok",
		"ragnarok.io/instance":         instance,
		"ragnarok.io/component":        "backend",
		"app.kubernetes.io/managed-by": "ragnarok-operator",
	}
	existing, err := kube.AppsV1().Deployments(ns).Get(ctx, deployName, metav1.GetOptions{})
	if err == nil {
		c := &existing.Spec.Template.Spec.Containers[0]
		c.Image = image
		c.Env = env
		_, err = kube.AppsV1().Deployments(ns).Update(ctx, existing, metav1.UpdateOptions{})
		return err
	}
	if !apierrors.IsNotFound(err) {
		return err
	}
	replicas := int32(1)
	deploy := &appsv1.Deployment{
		ObjectMeta: metav1.ObjectMeta{Name: deployName, Namespace: ns, Labels: labels},
		Spec: appsv1.DeploymentSpec{
			Replicas: &replicas,
			Selector: &metav1.LabelSelector{MatchLabels: map[string]string{"app": "ragnarok", "ragnarok.io/instance": instance, "ragnarok.io/component": "backend"}},
			Template: corev1.PodTemplateSpec{
				ObjectMeta: metav1.ObjectMeta{Labels: map[string]string{"app": "ragnarok", "ragnarok.io/instance": instance, "ragnarok.io/component": "backend"}},
				Spec: corev1.PodSpec{
					Containers: []corev1.Container{{
						Name: "backend", Image: image,
						Ports: []corev1.ContainerPort{{ContainerPort: 5010, Name: "http"}},
						Env:   env,
					}},
				},
			},
		},
	}
	_, err = kube.AppsV1().Deployments(ns).Create(ctx, deploy, metav1.CreateOptions{})
	return err
}

func ensureFrontendDeployment(ctx context.Context, kube kubernetes.Interface, ns, instance, deployName, image string) error {
	labels := map[string]string{
		"app":                          "ragnarok-ui",
		"ragnarok.io/instance":         instance,
		"app.kubernetes.io/managed-by": "ragnarok-operator",
	}
	existing, err := kube.AppsV1().Deployments(ns).Get(ctx, deployName, metav1.GetOptions{})
	if err == nil {
		existing.Spec.Template.Spec.Containers[0].Image = image
		_, err = kube.AppsV1().Deployments(ns).Update(ctx, existing, metav1.UpdateOptions{})
		return err
	}
	if !apierrors.IsNotFound(err) {
		return err
	}
	replicas := int32(1)
	deploy := &appsv1.Deployment{
		ObjectMeta: metav1.ObjectMeta{Name: deployName, Namespace: ns, Labels: labels},
		Spec: appsv1.DeploymentSpec{
			Replicas: &replicas,
			Selector: &metav1.LabelSelector{MatchLabels: map[string]string{"app": "ragnarok-ui", "ragnarok.io/instance": instance}},
			Template: corev1.PodTemplateSpec{
				ObjectMeta: metav1.ObjectMeta{Labels: map[string]string{"app": "ragnarok-ui", "ragnarok.io/instance": instance}},
				Spec: corev1.PodSpec{
					Containers: []corev1.Container{{
						Name: "frontend", Image: image,
						Ports: []corev1.ContainerPort{{ContainerPort: 80, Name: "http"}},
					}},
				},
			},
		},
	}
	_, err = kube.AppsV1().Deployments(ns).Create(ctx, deploy, metav1.CreateOptions{})
	return err
}

func ensureDatabaseSecret(ctx context.Context, kube kubernetes.Interface, ns, deployName, databaseURL string) (string, error) {
	if databaseURL == "" {
		return "", nil
	}
	secretName := deployName + "-db"
	secret := &corev1.Secret{
		ObjectMeta: metav1.ObjectMeta{
			Name:      secretName,
			Namespace: ns,
			Labels: map[string]string{
				"app.kubernetes.io/managed-by": "ragnarok-operator",
			},
		},
		Type: corev1.SecretTypeOpaque,
		StringData: map[string]string{
			"database-url": databaseURL,
		},
	}
	existing, err := kube.CoreV1().Secrets(ns).Get(ctx, secretName, metav1.GetOptions{})
	if err == nil {
		existing.StringData = secret.StringData
		_, err = kube.CoreV1().Secrets(ns).Update(ctx, existing, metav1.UpdateOptions{})
		return secretName, err
	}
	if !apierrors.IsNotFound(err) {
		return "", err
	}
	_, err = kube.CoreV1().Secrets(ns).Create(ctx, secret, metav1.CreateOptions{})
	return secretName, err
}

func ensureJwtSecret(ctx context.Context, kube kubernetes.Interface, ns, deployName, jwt string) (string, error) {
	if jwt == "" {
		return "", nil
	}
	secretName := deployName + "-jwt"
	secret := &corev1.Secret{
		ObjectMeta: metav1.ObjectMeta{
			Name:      secretName,
			Namespace: ns,
			Labels:    map[string]string{"app.kubernetes.io/managed-by": "ragnarok-operator"},
		},
		Type:       corev1.SecretTypeOpaque,
		StringData: map[string]string{"jwt-secret": jwt},
	}
	existing, err := kube.CoreV1().Secrets(ns).Get(ctx, secretName, metav1.GetOptions{})
	if err == nil {
		existing.StringData = secret.StringData
		_, err = kube.CoreV1().Secrets(ns).Update(ctx, existing, metav1.UpdateOptions{})
		return secretName, err
	}
	if !apierrors.IsNotFound(err) {
		return "", err
	}
	_, err = kube.CoreV1().Secrets(ns).Create(ctx, secret, metav1.CreateOptions{})
	return secretName, err
}

func backendContainerEnv(dbSecretName, jwtSecretName string) []corev1.EnvVar {
	env := []corev1.EnvVar{{Name: "PORT", Value: "5010"}}
	if jwtSecretName != "" {
		env = append(env, corev1.EnvVar{
			Name: "JWT_SECRET",
			ValueFrom: &corev1.EnvVarSource{
				SecretKeyRef: &corev1.SecretKeySelector{
					LocalObjectReference: corev1.LocalObjectReference{Name: jwtSecretName},
					Key:                  "jwt-secret",
				},
			},
		})
	}
	if dbSecretName != "" {
		env = append(env, corev1.EnvVar{
			Name: "DATABASE_URL",
			ValueFrom: &corev1.EnvVarSource{
				SecretKeyRef: &corev1.SecretKeySelector{
					LocalObjectReference: corev1.LocalObjectReference{Name: dbSecretName},
					Key:                  "database-url",
				},
			},
		})
	} else {
		env = append(env, corev1.EnvVar{
			Name:  "DATABASE_URL",
			Value: "sqlite:/app/data/ragnarok.db?mode=rwc",
		})
	}
	return env
}

func ensureService(ctx context.Context, kube kubernetes.Interface, ns, instance, deployName string) error {
	svcName := deployName + "-api"
	existing, err := kube.CoreV1().Services(ns).Get(ctx, svcName, metav1.GetOptions{})
	port := corev1.ServicePort{Port: 5010, TargetPort: intstrFromInt(5010), Name: "http"}
	if err == nil {
		existing.Spec.Ports = []corev1.ServicePort{port}
		_, err = kube.CoreV1().Services(ns).Update(ctx, existing, metav1.UpdateOptions{})
		return err
	}
	if !apierrors.IsNotFound(err) {
		return err
	}
	svc := &corev1.Service{
		ObjectMeta: metav1.ObjectMeta{
			Name:      svcName,
			Namespace: ns,
			Labels: map[string]string{
				"app":                  "ragnarok",
				"ragnarok.io/instance": instance,
			},
		},
		Spec: corev1.ServiceSpec{
			Selector: map[string]string{"app": "ragnarok", "ragnarok.io/instance": instance},
			Ports:    []corev1.ServicePort{port},
			Type:     corev1.ServiceTypeClusterIP,
		},
	}
	_, err = kube.CoreV1().Services(ns).Create(ctx, svc, metav1.CreateOptions{})
	return err
}

func ensureFrontendService(ctx context.Context, kube kubernetes.Interface, ns, instance, deployName string) error {
	svcName := deployName + "-ui"
	port := corev1.ServicePort{Port: 80, TargetPort: intstrFromInt(80), Name: "http"}
	existing, err := kube.CoreV1().Services(ns).Get(ctx, svcName, metav1.GetOptions{})
	if err == nil {
		existing.Spec.Ports = []corev1.ServicePort{port}
		_, err = kube.CoreV1().Services(ns).Update(ctx, existing, metav1.UpdateOptions{})
		return err
	}
	if !apierrors.IsNotFound(err) {
		return err
	}
	svc := &corev1.Service{
		ObjectMeta: metav1.ObjectMeta{
			Name:      svcName,
			Namespace: ns,
			Labels:    map[string]string{"app": "ragnarok-ui", "ragnarok.io/instance": instance},
		},
		Spec: corev1.ServiceSpec{
			Selector: map[string]string{"app": "ragnarok-ui", "ragnarok.io/instance": instance},
			Ports:    []corev1.ServicePort{port},
			Type:     corev1.ServiceTypeClusterIP,
		},
	}
	_, err = kube.CoreV1().Services(ns).Create(ctx, svc, metav1.CreateOptions{})
	return err
}

func intstrFromInt(p int) intstr.IntOrString {
	return intstr.IntOrString{Type: intstr.Int, IntVal: int32(p)}
}

func ensureIngress(ctx context.Context, kube kubernetes.Interface, inst *unstructured.Unstructured, ns, instance, deployName string) error {
	host, _, _ := unstructured.NestedString(inst.Object, "spec", "ingressHost")
	if host == "" {
		return nil
	}
	ingName := deployName + "-ingress"
	pathType := networkingv1.PathTypePrefix
	ing := &networkingv1.Ingress{
		ObjectMeta: metav1.ObjectMeta{
			Name:      ingName,
			Namespace: ns,
			Labels: map[string]string{
				"app":                  "ragnarok",
				"ragnarok.io/instance": instance,
			},
		},
		Spec: networkingv1.IngressSpec{
			Rules: []networkingv1.IngressRule{{
				Host: host,
				IngressRuleValue: networkingv1.IngressRuleValue{
					HTTP: &networkingv1.HTTPIngressRuleValue{
						Paths: []networkingv1.HTTPIngressPath{{
							Path:     "/",
							PathType: &pathType,
							Backend: networkingv1.IngressBackend{
								Service: &networkingv1.IngressServiceBackend{
									Name: deployName + "-api",
									Port: networkingv1.ServiceBackendPort{Number: 5010},
								},
							},
						}},
					},
				},
			}},
		},
	}
	existing, err := kube.NetworkingV1().Ingresses(ns).Get(ctx, ingName, metav1.GetOptions{})
	if err == nil {
		existing.Spec = ing.Spec
		_, err = kube.NetworkingV1().Ingresses(ns).Update(ctx, existing, metav1.UpdateOptions{})
		return err
	}
	if !apierrors.IsNotFound(err) {
		return err
	}
	_, err = kube.NetworkingV1().Ingresses(ns).Create(ctx, ing, metav1.CreateOptions{})
	return err
}

func deploymentReady(ctx context.Context, kube kubernetes.Interface, ns, name string) (bool, string) {
	dep, err := kube.AppsV1().Deployments(ns).Get(ctx, name, metav1.GetOptions{})
	if err != nil {
		return false, err.Error()
	}
	desired := int32(1)
	if dep.Spec.Replicas != nil {
		desired = *dep.Spec.Replicas
	}
	msg := fmt.Sprintf("%d/%d replicas ready", dep.Status.ReadyReplicas, desired)
	return dep.Status.ReadyReplicas >= desired && desired > 0, msg
}

func updateStatus(ctx context.Context, dyn dynamic.Interface, inst *unstructured.Unstructured, phase, message string) error {
	return updateInstanceStatus(ctx, dyn, inst, phase, message, phase == "Ready", phase == "Ready")
}

func updateInstanceStatus(
	ctx context.Context,
	dyn dynamic.Interface,
	inst *unstructured.Unstructured,
	phase, message string,
	backendReady, frontendReady bool,
) error {
	u := inst.DeepCopy()
	if err := unstructured.SetNestedField(u.Object, phase, "status", "phase"); err != nil {
		return err
	}
	if message != "" {
		if err := unstructured.SetNestedField(u.Object, message, "status", "message"); err != nil {
			return err
		}
	}
	setInstanceConditions(u, backendReady, frontendReady, phase)
	_, err := dyn.Resource(riGVR).Namespace(inst.GetNamespace()).UpdateStatus(ctx, u, metav1.UpdateOptions{})
	return err
}

func setInstanceConditions(u *unstructured.Unstructured, backendReady, frontendReady bool, phase string) {
	now := metav1.Now().Format(time.RFC3339)
	reconciledStatus := "False"
	if phase == "Ready" {
		reconciledStatus = "True"
	}
	backendStatus := "False"
	if backendReady {
		backendStatus = "True"
	}
	frontendStatus := "False"
	if frontendReady {
		frontendStatus = "True"
	}
	conditions := []interface{}{
		map[string]interface{}{
			"type":               "Reconciled",
			"status":             reconciledStatus,
			"reason":             "ReconcileLoop",
			"message":            phase,
			"lastTransitionTime": now,
		},
		map[string]interface{}{
			"type":               "BackendReady",
			"status":             backendStatus,
			"reason":             "DeploymentAvailable",
			"message":            fmt.Sprintf("backend deployment ready=%v", backendReady),
			"lastTransitionTime": now,
		},
		map[string]interface{}{
			"type":               "FrontendReady",
			"status":             frontendStatus,
			"reason":             "DeploymentAvailable",
			"message":            fmt.Sprintf("frontend deployment ready=%v", frontendReady),
			"lastTransitionTime": now,
		},
	}
	_ = unstructured.SetNestedSlice(u.Object, conditions, "status", "conditions")
}

func reconcileRuntimePools(ctx context.Context, dyn dynamic.Interface, kube kubernetes.Interface) error {
	list, err := dyn.Resource(runtimePoolGVR).List(ctx, metav1.ListOptions{})
	if err != nil {
		return fmt.Errorf("list RuntimePool: %w", err)
	}
	nodes, err := kube.CoreV1().Nodes().List(ctx, metav1.ListOptions{})
	if err != nil {
		return fmt.Errorf("list nodes: %w", err)
	}
	for _, pool := range list.Items {
		poolName := pool.GetName()
		selector, _, _ := unstructured.NestedStringMap(pool.Object, "spec", "nodeSelector")
		total, ready := 0, 0
		matching := map[string]bool{}
		for _, node := range nodes.Items {
			if !nodeMatchesPoolSelector(&node, selector) {
				continue
			}
			total++
			matching[node.Name] = true
			nodeReady := false
			for _, c := range node.Status.Conditions {
				if c.Type == corev1.NodeReady && c.Status == corev1.ConditionTrue {
					nodeReady = true
					ready++
					break
				}
			}
			if nodeReady {
				patch := map[string]interface{}{
					"metadata": map[string]interface{}{
						"labels": map[string]string{
							"ragnarok.zyvor.dev/runtime-pool-member": poolName,
							"ragnarok.zyvor.dev/runtime-pool-ready":  "true",
						},
					},
				}
				b, _ := json.Marshal(patch)
				_, _ = kube.CoreV1().Nodes().Patch(ctx, node.Name, types.MergePatchType, b, metav1.PatchOptions{})
			}
		}
		// Remove stale pool member labels from nodes that no longer match.
		for _, node := range nodes.Items {
			if matching[node.Name] {
				continue
			}
			if node.Labels["ragnarok.zyvor.dev/runtime-pool-member"] != poolName {
				continue
			}
			newLabels := map[string]string{}
			for k, v := range node.Labels {
				if k == "ragnarok.zyvor.dev/runtime-pool-member" || k == "ragnarok.zyvor.dev/runtime-pool-ready" {
					continue
				}
				newLabels[k] = v
			}
			patch := map[string]interface{}{
				"metadata": map[string]interface{}{
					"labels": newLabels,
				},
			}
			b, _ := json.Marshal(patch)
			_, _ = kube.CoreV1().Nodes().Patch(ctx, node.Name, types.MergePatchType, b, metav1.PatchOptions{})
		}
		phase := "Ready"
		if total == 0 {
			phase = "NoCapacity"
		} else if ready == 0 {
			phase = "Degraded"
		}
		u := pool.DeepCopy()
		msg := fmt.Sprintf("%d/%d nodes ready", ready, total)
		_ = unstructured.SetNestedField(u.Object, phase, "status", "phase")
		_ = unstructured.SetNestedField(u.Object, int64(total), "status", "nodeCount")
		_ = unstructured.SetNestedField(u.Object, int64(ready), "status", "readyNodes")
		_ = unstructured.SetNestedField(u.Object, msg, "status", "message")
		setRuntimePoolConditions(u, total, ready)
		if _, err := dyn.Resource(runtimePoolGVR).UpdateStatus(ctx, u, metav1.UpdateOptions{}); err != nil {
			log.Printf("runtime pool status %s: %v", pool.GetName(), err)
		}
	}
	return nil
}

func setRuntimePoolConditions(u *unstructured.Unstructured, total, ready int) {
	now := metav1.Now().Format(time.RFC3339)
	poolReady := total > 0 && ready > 0
	poolReadyStatus := "False"
	if poolReady {
		poolReadyStatus = "True"
	}
	conditions := []interface{}{
		map[string]interface{}{
			"type":               "NodesSynced",
			"status":             "True",
			"reason":             "ReconcileSuccess",
			"message":            fmt.Sprintf("%d/%d nodes ready", ready, total),
			"lastTransitionTime": now,
		},
		map[string]interface{}{
			"type":               "PoolReady",
			"status":             poolReadyStatus,
			"reason":             "CapacityCheck",
			"message":            fmt.Sprintf("pool capacity: %d nodes (%d ready)", total, ready),
			"lastTransitionTime": now,
		},
	}
	_ = unstructured.SetNestedSlice(u.Object, conditions, "status", "conditions")
}

func nodeMatchesPoolSelector(node *corev1.Node, selector map[string]string) bool {
	if len(selector) == 0 {
		return true
	}
	for k, v := range selector {
		if node.Labels[k] != v {
			return false
		}
	}
	return true
}
