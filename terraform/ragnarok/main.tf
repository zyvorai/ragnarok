# Example: manage a VM via the Ragnarok API.
#
# Local provider (before registry publish):
#   1. make -C ../provider/ragnarok install
#   2. Add to ~/.terraformrc:
#        provider_installation {
#          dev_overrides {
#            "ssahani/ragnarok" = "/absolute/path/to/ragnarok/terraform/provider/ragnarok"
#          }
#          direct {}
#        }
#   3. terraform init && terraform apply

terraform {
  required_providers {
    ragnarok = {
      source  = "ssahani/ragnarok"
      version = "~> 0.2"
    }
  }
}

provider "ragnarok" {
  api_url    = var.api_url
  token      = var.token
  cluster_id = var.cluster_id
}

variable "api_url" {
  type        = string
  description = "Ragnarok API base URL (e.g. https://ragnarok.example.com/api/v1)"
  default     = "http://127.0.0.1:5010/api/v1"
}

variable "token" {
  type        = string
  sensitive   = true
  description = "JWT access token"
}

variable "cluster_id" {
  type        = string
  default     = ""
  description = "Optional registered cluster ID (X-Cluster-Id header)"
}

resource "ragnarok_vm" "example" {
  name       = "tf-demo"
  cpu        = 2
  memory     = "4Gi"
  disk       = "20Gi"
  image      = "ubuntu:22.04"
  cluster_id = var.cluster_id
}

output "vm_name" {
  value = ragnarok_vm.example.name
}
