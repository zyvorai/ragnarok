// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Package ragnarok provides a Go client for the Ragnarok platform API.
package ragnarok

import (
	"bytes"
	"context"
	"encoding/json"
	"fmt"
	"io"
	"net/http"
	"strings"
	"time"
)

// Client calls Ragnarok REST APIs.
type Client struct {
	BaseURL    string
	HTTPClient *http.Client
	Token      string
}

// NewClient returns a client with the given API base (e.g. http://localhost:5010/api/v1).
func NewClient(baseURL, token string) *Client {
	return &Client{
		BaseURL: strings.TrimRight(baseURL, "/"),
		HTTPClient: &http.Client{Timeout: 30 * time.Second},
		Token: token,
	}
}

type envelope struct {
	Success bool            `json:"success"`
	Data    json.RawMessage `json:"data"`
}

// PhaseCatalog is returned by GET /platform/phases.
type PhaseCatalog struct {
	FromPhase int          `json:"fromPhase"`
	ToPhase   int          `json:"toPhase"`
	Shipped   int          `json:"shipped"`
	Scaffold  int          `json:"scaffold"`
	Planned   int          `json:"planned"`
	Phases    []PhaseEntry `json:"phases"`
}

// PhaseEntry describes one roadmap phase.
type PhaseEntry struct {
	ID      int    `json:"id"`
	Name    string `json:"name"`
	Theme   string `json:"theme"`
	Status  string `json:"status"`
	APIPath string `json:"apiPath,omitempty"`
	Summary string `json:"summary"`
}

// VmList is returned by GET /vms.
type VmList struct {
	VMs []VmSummary `json:"vms"`
}

// VmSummary is a lightweight VM row.
type VmSummary struct {
	ID     string `json:"id"`
	Name   string `json:"name"`
	Status string `json:"status,omitempty"`
}

// EcosystemSummary is returned by GET /platform/ecosystem/summary.
type EcosystemSummary struct {
	FromPhase int `json:"fromPhase"`
	ToPhase   int `json:"toPhase"`
	Shipped   int `json:"shipped"`
	Scaffold  int `json:"scaffold"`
	Planned   int `json:"planned"`
	Total     int `json:"total"`
}

// GetPhases fetches the ecosystem phase catalog.
func (c *Client) GetPhases(ctx context.Context) (*PhaseCatalog, error) {
	var out PhaseCatalog
	if err := c.getJSON(ctx, "/platform/phases", &out); err != nil {
		return nil, err
	}
	return &out, nil
}

// GetEcosystemSummary fetches phase counts.
func (c *Client) GetEcosystemSummary(ctx context.Context) (*EcosystemSummary, error) {
	var out EcosystemSummary
	if err := c.getJSON(ctx, "/platform/ecosystem/summary", &out); err != nil {
		return nil, err
	}
	return &out, nil
}

// ListVMs fetches VMs with optional limit query.
func (c *Client) ListVMs(ctx context.Context, limit int) (*VmList, error) {
	path := "/vms"
	if limit > 0 {
		path = fmt.Sprintf("/vms?limit=%d", limit)
	}
	var out VmList
	if err := c.getJSON(ctx, path, &out); err != nil {
		return nil, err
	}
	return &out, nil
}

// GetAutoscalingAdvisor fetches RL/self-tuning advisor (phase 26).
func (c *Client) GetAutoscalingAdvisor(ctx context.Context) (map[string]any, error) {
	return c.getJSONMap(ctx, "/intelligence/autoscaling/advisor")
}

// GetFederatedLearningStatus fetches federation learning status (phase 27).
func (c *Client) GetFederatedLearningStatus(ctx context.Context) (map[string]any, error) {
	return c.getJSONMap(ctx, "/intelligence/federated-learning/status")
}

// GetZeroTrustScore fetches zero-trust scorecard (phase 30).
func (c *Client) GetZeroTrustScore(ctx context.Context) (map[string]any, error) {
	return c.getJSONMap(ctx, "/platform/security/zero-trust-score")
}

// SyncMulticloudFromEnv triggers env/proxy cloud inventory sync.
func (c *Client) SyncMulticloudFromEnv(ctx context.Context) (map[string]any, error) {
	return c.getJSONMap(ctx, "/platform/multicloud/sync")
}

// Health checks GET /health (unauthenticated if exposed).
func (c *Client) Health(ctx context.Context) error {
	req, err := http.NewRequestWithContext(ctx, http.MethodGet, strings.TrimSuffix(c.BaseURL, "/api/v1")+"/health", nil)
	if err != nil {
		return err
	}
	resp, err := c.HTTPClient.Do(req)
	if err != nil {
		return err
	}
	defer resp.Body.Close()
	if resp.StatusCode >= 300 {
		return fmt.Errorf("health: HTTP %d", resp.StatusCode)
	}
	return nil
}

func (c *Client) getJSONMap(ctx context.Context, path string) (map[string]any, error) {
	var out map[string]any
	if err := c.getJSON(ctx, path, &out); err != nil {
		return nil, err
	}
	return out, nil
}

func (c *Client) getJSON(ctx context.Context, path string, dest any) error {
	req, err := http.NewRequestWithContext(ctx, http.MethodGet, c.BaseURL+path, nil)
	if err != nil {
		return err
	}
	if c.Token != "" {
		req.Header.Set("Authorization", "Bearer "+c.Token)
	}
	return c.do(req, dest)
}

func (c *Client) postJSON(ctx context.Context, path string, body any, dest any) error {
	raw, err := json.Marshal(body)
	if err != nil {
		return err
	}
	req, err := http.NewRequestWithContext(ctx, http.MethodPost, c.BaseURL+path, bytes.NewReader(raw))
	if err != nil {
		return err
	}
	req.Header.Set("Content-Type", "application/json")
	if c.Token != "" {
		req.Header.Set("Authorization", "Bearer "+c.Token)
	}
	return c.do(req, dest)
}

func (c *Client) do(req *http.Request, dest any) error {
	resp, err := c.HTTPClient.Do(req)
	if err != nil {
		return err
	}
	defer resp.Body.Close()
	data, err := io.ReadAll(resp.Body)
	if err != nil {
		return err
	}
	if resp.StatusCode >= 300 {
		return fmt.Errorf("%s: HTTP %d: %s", req.URL.Path, resp.StatusCode, string(data))
	}
	var env envelope
	if err := json.Unmarshal(data, &env); err != nil {
		return err
	}
	if dest == nil {
		return nil
	}
	return json.Unmarshal(env.Data, dest)
}
