// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

// Package main implements the Ragnarok Terraform provider (HTTP API client).
// Build: make -C terraform/provider/ragnarok build
package main

import (
	"bytes"
	"context"
	"encoding/json"
	"fmt"
	"io"
	"net/http"
	"os"
	"strings"

	"github.com/hashicorp/terraform-plugin-framework/datasource"
	"github.com/hashicorp/terraform-plugin-framework/provider"
	providerschema "github.com/hashicorp/terraform-plugin-framework/provider/schema"
	"github.com/hashicorp/terraform-plugin-framework/providerserver"
	"github.com/hashicorp/terraform-plugin-framework/resource"
	resourceschema "github.com/hashicorp/terraform-plugin-framework/resource/schema"
	"github.com/hashicorp/terraform-plugin-framework/types"
	"github.com/hashicorp/terraform-plugin-log/tflog"
)

const providerVersion = "0.4.0"

func main() {
	providerserver.Serve(context.Background(), New, providerserver.ServeOpts{
		Address: "registry.terraform.io/ssahani/ragnarok",
	})
}

func New() provider.Provider {
	return &ragnarokProvider{}
}

type ragnarokProvider struct{}

func (p *ragnarokProvider) Metadata(_ context.Context, _ provider.MetadataRequest, resp *provider.MetadataResponse) {
	resp.TypeName = "ragnarok"
	resp.Version = providerVersion
}

func (p *ragnarokProvider) Schema(_ context.Context, _ provider.SchemaRequest, resp *provider.SchemaResponse) {
	resp.Schema = providerschema.Schema{
		Attributes: map[string]providerschema.Attribute{
			"api_url": providerschema.StringAttribute{
				Optional:    true,
				Description: "Ragnarok API base URL (default: RAGNAROK_API_BASE or http://127.0.0.1:5010/api/v1)",
			},
			"token": providerschema.StringAttribute{
				Optional:    true,
				Sensitive:   true,
				Description: "JWT bearer token (default: RAGNAROK_TOKEN)",
			},
			"cluster_id": providerschema.StringAttribute{
				Optional:    true,
				Description: "Default cluster ID sent as X-Cluster-Id (default: RAGNAROK_CLUSTER_ID)",
			},
		},
	}
}

type providerData struct {
	apiURL    string
	token     string
	clusterID string
	client    *http.Client
}

func (p *providerData) applyHeaders(req *http.Request, resourceClusterID string) {
	req.Header.Set("Authorization", "Bearer "+p.token)
	req.Header.Set("Content-Type", "application/json")
	cluster := resourceClusterID
	if cluster == "" {
		cluster = p.clusterID
	}
	if cluster != "" {
		req.Header.Set("X-Cluster-Id", cluster)
	}
}

func (p *ragnarokProvider) Configure(ctx context.Context, req provider.ConfigureRequest, resp *provider.ConfigureResponse) {
	var cfg struct {
		APIURL    types.String `tfsdk:"api_url"`
		Token     types.String `tfsdk:"token"`
		ClusterID types.String `tfsdk:"cluster_id"`
	}
	resp.Diagnostics.Append(req.Config.Get(ctx, &cfg)...)
	if resp.Diagnostics.HasError() {
		return
	}

	apiURL := cfg.APIURL.ValueString()
	if apiURL == "" {
		apiURL = os.Getenv("RAGNAROK_API_BASE")
	}
	if apiURL == "" {
		apiURL = "http://127.0.0.1:5010/api/v1"
	}

	token := cfg.Token.ValueString()
	if token == "" {
		token = os.Getenv("RAGNAROK_TOKEN")
	}
	if token == "" {
		resp.Diagnostics.AddError("Missing token", "Set provider token or RAGNAROK_TOKEN")
		return
	}

	clusterID := cfg.ClusterID.ValueString()
	if clusterID == "" {
		clusterID = os.Getenv("RAGNAROK_CLUSTER_ID")
	}

	pd := &providerData{
		apiURL:    apiURL,
		token:     token,
		clusterID: clusterID,
		client:    &http.Client{},
	}
	resp.ResourceData = pd
	resp.DataSourceData = pd
}

func (p *ragnarokProvider) Resources(_ context.Context) []func() resource.Resource {
	return []func() resource.Resource{newVMResource, newTemplateResource}
}

func (p *ragnarokProvider) DataSources(_ context.Context) []func() datasource.DataSource {
	return nil
}

type vmResource struct{ client *providerData }

func newVMResource() resource.Resource { return &vmResource{} }

func (r *vmResource) Metadata(_ context.Context, req resource.MetadataRequest, resp *resource.MetadataResponse) {
	resp.TypeName = req.ProviderTypeName + "_vm"
}

func (r *vmResource) Schema(_ context.Context, _ resource.SchemaRequest, resp *resource.SchemaResponse) {
	resp.Schema = resourceschema.Schema{
		Attributes: map[string]resourceschema.Attribute{
			"name": resourceschema.StringAttribute{
				Required:    true,
				Description: "VM name",
			},
			"cpu": resourceschema.Int64Attribute{Required: true},
			"memory": resourceschema.StringAttribute{Required: true},
			"disk":   resourceschema.StringAttribute{Required: true},
			"image":  resourceschema.StringAttribute{Required: true},
			"cluster_id": resourceschema.StringAttribute{
				Optional:    true,
				Description: "Target cluster ID (overrides provider cluster_id)",
			},
		},
	}
}

func (r *vmResource) Configure(_ context.Context, req resource.ConfigureRequest, resp *resource.ConfigureResponse) {
	r.client, _ = req.ProviderData.(*providerData)
}

func (r *vmResource) Create(ctx context.Context, req resource.CreateRequest, resp *resource.CreateResponse) {
	var plan vmModel
	resp.Diagnostics.Append(req.Plan.Get(ctx, &plan)...)
	if resp.Diagnostics.HasError() {
		return
	}

	body, err := json.Marshal(map[string]any{
		"name":   plan.Name.ValueString(),
		"cpu":    plan.CPU.ValueInt64(),
		"memory": plan.Memory.ValueString(),
		"disk":   plan.Disk.ValueString(),
		"image":  plan.Image.ValueString(),
	})
	if err != nil {
		resp.Diagnostics.AddError("Marshal error", err.Error())
		return
	}

	httpReq, err := http.NewRequestWithContext(
		ctx,
		http.MethodPost,
		r.client.apiURL+"/vms",
		bytes.NewReader(body),
	)
	if err != nil {
		resp.Diagnostics.AddError("Request error", err.Error())
		return
	}
	r.client.applyHeaders(httpReq, plan.ClusterID.ValueString())

	res, err := r.client.client.Do(httpReq)
	if err != nil {
		resp.Diagnostics.AddError("API error", err.Error())
		return
	}
	defer res.Body.Close()
	if res.StatusCode >= 300 {
		b, _ := io.ReadAll(res.Body)
		resp.Diagnostics.AddError("Create VM failed", fmt.Sprintf("%s: %s", res.Status, string(b)))
		return
	}

	tflog.Info(ctx, "created VM", map[string]any{"name": plan.Name.ValueString()})
	resp.Diagnostics.Append(resp.State.Set(ctx, &plan)...)
}

func (r *vmResource) Read(ctx context.Context, req resource.ReadRequest, resp *resource.ReadResponse) {
	var state vmModel
	resp.Diagnostics.Append(req.State.Get(ctx, &state)...)
	if resp.Diagnostics.HasError() {
		return
	}
	resp.Diagnostics.Append(resp.State.Set(ctx, &state)...)
}

func (r *vmResource) Update(ctx context.Context, req resource.UpdateRequest, resp *resource.UpdateResponse) {
	var plan, state vmModel
	resp.Diagnostics.Append(req.Plan.Get(ctx, &plan)...)
	resp.Diagnostics.Append(req.State.Get(ctx, &state)...)
	if resp.Diagnostics.HasError() {
		return
	}

	vmID := plan.Name.ValueString()
	cluster := plan.ClusterID.ValueString()

	if plan.CPU.ValueInt64() != state.CPU.ValueInt64() {
		body, _ := json.Marshal(map[string]any{"cores": plan.CPU.ValueInt64()})
		if err := r.putJSON(ctx, "/vms/"+vmID+"/hardware/cpu", body, cluster); err != nil {
			resp.Diagnostics.AddError("Update CPU failed", err.Error())
			return
		}
	}
	if plan.Memory.ValueString() != state.Memory.ValueString() {
		body, _ := json.Marshal(map[string]any{"memory": plan.Memory.ValueString()})
		if err := r.putJSON(ctx, "/vms/"+vmID+"/hardware/memory", body, cluster); err != nil {
			resp.Diagnostics.AddError("Update memory failed", err.Error())
			return
		}
	}

	resp.Diagnostics.Append(resp.State.Set(ctx, &plan)...)
}

func (r *vmResource) putJSON(ctx context.Context, path string, body []byte, clusterID string) error {
	httpReq, err := http.NewRequestWithContext(ctx, http.MethodPut, r.client.apiURL+path, bytes.NewReader(body))
	if err != nil {
		return err
	}
	r.client.applyHeaders(httpReq, clusterID)
	res, err := r.client.client.Do(httpReq)
	if err != nil {
		return err
	}
	defer res.Body.Close()
	if res.StatusCode >= 300 {
		b, _ := io.ReadAll(res.Body)
		return fmt.Errorf("%s: %s", res.Status, string(b))
	}
	return nil
}

func (r *vmResource) Delete(ctx context.Context, req resource.DeleteRequest, resp *resource.DeleteResponse) {
	var state vmModel
	resp.Diagnostics.Append(req.State.Get(ctx, &state)...)
	if resp.Diagnostics.HasError() {
		return
	}

	httpReq, err := http.NewRequestWithContext(
		ctx,
		http.MethodDelete,
		r.client.apiURL+"/vms/"+state.Name.ValueString(),
		nil,
	)
	if err != nil {
		resp.Diagnostics.AddError("Request error", err.Error())
		return
	}
	r.client.applyHeaders(httpReq, state.ClusterID.ValueString())

	res, err := r.client.client.Do(httpReq)
	if err != nil {
		resp.Diagnostics.AddError("API error", err.Error())
		return
	}
	if res.Body != nil {
		_, _ = io.Copy(io.Discard, res.Body)
		res.Body.Close()
	}
}

type vmModel struct {
	Name      types.String `tfsdk:"name"`
	CPU       types.Int64  `tfsdk:"cpu"`
	Memory    types.String `tfsdk:"memory"`
	Disk      types.String `tfsdk:"disk"`
	Image     types.String `tfsdk:"image"`
	ClusterID types.String `tfsdk:"cluster_id"`
}

type templateResource struct{ client *providerData }

func newTemplateResource() resource.Resource { return &templateResource{} }

func (r *templateResource) Metadata(_ context.Context, req resource.MetadataRequest, resp *resource.MetadataResponse) {
	resp.TypeName = req.ProviderTypeName + "_template"
}

func (r *templateResource) Schema(_ context.Context, _ resource.SchemaRequest, resp *resource.SchemaResponse) {
	resp.Schema = resourceschema.Schema{
		Attributes: map[string]resourceschema.Attribute{
			"name":        resourceschema.StringAttribute{Required: true},
			"description": resourceschema.StringAttribute{Optional: true},
			"cpu":         resourceschema.Int64Attribute{Required: true},
			"memory":      resourceschema.StringAttribute{Required: true},
			"disk":        resourceschema.StringAttribute{Required: true},
			"image":       resourceschema.StringAttribute{Required: true},
		},
	}
}

func (r *templateResource) Configure(_ context.Context, req resource.ConfigureRequest, resp *resource.ConfigureResponse) {
	r.client, _ = req.ProviderData.(*providerData)
}

func (r *templateResource) Create(ctx context.Context, req resource.CreateRequest, resp *resource.CreateResponse) {
	var plan templateModel
	resp.Diagnostics.Append(req.Plan.Get(ctx, &plan)...)
	if resp.Diagnostics.HasError() {
		return
	}
	body, err := json.Marshal(map[string]any{
		"name":        plan.Name.ValueString(),
		"description": plan.Description.ValueString(),
		"cpu":         plan.CPU.ValueInt64(),
		"memory":      plan.Memory.ValueString(),
		"disk":        plan.Disk.ValueString(),
		"image":       plan.Image.ValueString(),
	})
	if err != nil {
		resp.Diagnostics.AddError("Marshal error", err.Error())
		return
	}
	httpReq, err := http.NewRequestWithContext(ctx, http.MethodPost, r.client.apiURL+"/templates", bytes.NewReader(body))
	if err != nil {
		resp.Diagnostics.AddError("Request error", err.Error())
		return
	}
	r.client.applyHeaders(httpReq, "")
	res, err := r.client.client.Do(httpReq)
	if err != nil {
		resp.Diagnostics.AddError("API error", err.Error())
		return
	}
	defer res.Body.Close()
	if res.StatusCode >= 300 {
		b, _ := io.ReadAll(res.Body)
		resp.Diagnostics.AddError("Create template failed", fmt.Sprintf("%s: %s", res.Status, string(b)))
		return
	}
	resp.Diagnostics.Append(resp.State.Set(ctx, &plan)...)
}

func (r *templateResource) Read(ctx context.Context, req resource.ReadRequest, resp *resource.ReadResponse) {
	var state templateModel
	resp.Diagnostics.Append(req.State.Get(ctx, &state)...)
	if resp.Diagnostics.HasError() {
		return
	}
	resp.Diagnostics.Append(resp.State.Set(ctx, &state)...)
}

func (r *templateResource) Update(ctx context.Context, req resource.UpdateRequest, resp *resource.UpdateResponse) {
	var plan templateModel
	resp.Diagnostics.Append(req.Plan.Get(ctx, &plan)...)
	if resp.Diagnostics.HasError() {
		return
	}
	resp.Diagnostics.Append(resp.State.Set(ctx, &plan)...)
}

func (r *templateResource) Delete(ctx context.Context, req resource.DeleteRequest, resp *resource.DeleteResponse) {
	var state templateModel
	resp.Diagnostics.Append(req.State.Get(ctx, &state)...)
	if resp.Diagnostics.HasError() {
		return
	}
	slug := strings.ToLower(strings.ReplaceAll(state.Name.ValueString(), " ", "-"))
	httpReq, err := http.NewRequestWithContext(ctx, http.MethodDelete, r.client.apiURL+"/templates/"+slug, nil)
	if err != nil {
		resp.Diagnostics.AddError("Request error", err.Error())
		return
	}
	r.client.applyHeaders(httpReq, "")
	res, err := r.client.client.Do(httpReq)
	if err != nil {
		resp.Diagnostics.AddError("API error", err.Error())
		return
	}
	if res.Body != nil {
		_, _ = io.Copy(io.Discard, res.Body)
		res.Body.Close()
	}
}

type templateModel struct {
	Name        types.String `tfsdk:"name"`
	Description types.String `tfsdk:"description"`
	CPU         types.Int64  `tfsdk:"cpu"`
	Memory      types.String `tfsdk:"memory"`
	Disk        types.String `tfsdk:"disk"`
	Image       types.String `tfsdk:"image"`
}
