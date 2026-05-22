// Minimal reconciler for RagnarokInstance CRDs.
// Ensures a ragnarok-backend Deployment exists in the instance namespace.
package main

import (
	"context"
	"fmt"
	"log"
	"os"
	"time"

	appsv1 "k8s.io/api/apps/v1"
	corev1 "k8s.io/api/core/v1"
	apierrors "k8s.io/apimachinery/pkg/api/errors"
	metav1 "k8s.io/apimachinery/pkg/apis/meta/v1"
	"k8s.io/apimachinery/pkg/apis/meta/v1/unstructured"
	"k8s.io/apimachinery/pkg/runtime/schema"
	"k8s.io/client-go/dynamic"
	"k8s.io/client-go/kubernetes"
	"k8s.io/client-go/rest"
	"k8s.io/client-go/tools/clientcmd"
)

var riGVR = schema.GroupVersionResource{
	Group:    "ragnarok.io",
	Version:  "v1alpha1",
	Resource: "ragnarokinstances",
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
	log.Printf("ragnarok operator started (interval=%s, image=%s)", interval, defaultImage)

	for {
		if err := reconcileAll(context.Background(), dyn, kube, defaultImage); err != nil {
			log.Printf("reconcile error: %v", err)
		}
		time.Sleep(interval)
	}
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

func reconcileAll(ctx context.Context, dyn dynamic.Interface, kube kubernetes.Interface, defaultImage string) error {
	list, err := dyn.Resource(riGVR).Namespace("").List(ctx, metav1.ListOptions{})
	if err != nil {
		return fmt.Errorf("list RagnarokInstance: %w", err)
	}
	for _, item := range list.Items {
		if err := reconcileOne(ctx, dyn, kube, &item, defaultImage); err != nil {
			log.Printf("reconcile %s/%s: %v", item.GetNamespace(), item.GetName(), err)
		}
	}
	return nil
}

func reconcileOne(ctx context.Context, dyn dynamic.Interface, kube kubernetes.Interface, inst *unstructured.Unstructured, defaultImage string) error {
	ns := inst.GetNamespace()
	name := inst.GetName()
	deployName := "ragnarok-" + name

	image, _, _ := unstructured.NestedString(inst.Object, "spec", "image")
	if image == "" {
		image = defaultImage
	}

	existing, err := kube.AppsV1().Deployments(ns).Get(ctx, deployName, metav1.GetOptions{})
	if err == nil {
		if existing.Spec.Template.Spec.Containers[0].Image != image {
			existing.Spec.Template.Spec.Containers[0].Image = image
			_, err = kube.AppsV1().Deployments(ns).Update(ctx, existing, metav1.UpdateOptions{})
		}
		return err
	}
	if !apierrors.IsNotFound(err) {
		return err
	}

	replicas := int32(1)
	deploy := &appsv1.Deployment{
		ObjectMeta: metav1.ObjectMeta{
			Name:      deployName,
			Namespace: ns,
			Labels: map[string]string{
				"app":                          "ragnarok",
				"ragnarok.io/instance":         name,
				"app.kubernetes.io/managed-by": "ragnarok-operator",
			},
		},
		Spec: appsv1.DeploymentSpec{
			Replicas: &replicas,
			Selector: &metav1.LabelSelector{
				MatchLabels: map[string]string{"app": "ragnarok", "ragnarok.io/instance": name},
			},
			Template: corev1.PodTemplateSpec{
				ObjectMeta: metav1.ObjectMeta{
					Labels: map[string]string{"app": "ragnarok", "ragnarok.io/instance": name},
				},
				Spec: corev1.PodSpec{
					Containers: []corev1.Container{
						{
							Name:  "backend",
							Image: image,
							Ports: []corev1.ContainerPort{{ContainerPort: 5010, Name: "http"}},
							Env: []corev1.EnvVar{
								{Name: "PORT", Value: "5010"},
							},
						},
					},
				},
			},
		},
	}

	_, err = kube.AppsV1().Deployments(ns).Create(ctx, deploy, metav1.CreateOptions{})
	if err != nil {
		return err
	}

	return updateStatus(ctx, dyn, inst, "Ready")
}

func updateStatus(ctx context.Context, dyn dynamic.Interface, inst *unstructured.Unstructured, phase string) error {
	u := inst.DeepCopy()
	if err := unstructured.SetNestedField(u.Object, phase, "status", "phase"); err != nil {
		return err
	}
	_, err := dyn.Resource(riGVR).Namespace(inst.GetNamespace()).UpdateStatus(ctx, u, metav1.UpdateOptions{})
	return err
}
