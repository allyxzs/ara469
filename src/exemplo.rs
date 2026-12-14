//! Exemplo embutido da demo — os mesmos três arquivos de `exemplo/`,
//! conferidos por teste para nunca divergirem.

use crate::nucleo::ArquivoEntrada;

pub fn arquivos() -> Vec<ArquivoEntrada> {
    vec![
        ArquivoEntrada::novo("main.tf", r#"terraform {
  required_providers {
    aws = {
      source = "hashicorp/aws"
    }
  }
}

provider "aws" {
  region = "sa-east-1"
}

resource "aws_security_group" "web" {
  name = "loja-web"

  ingress {
    from_port   = 22
    to_port     = 22
    protocol    = "tcp"
    cidr_blocks = ["0.0.0.0/0"]
  }
}

resource "aws_s3_bucket" "assets" {
  bucket = "loja-assets-publicos"
  acl    = "public-read"
}

resource "aws_db_instance" "principal" {
  engine              = "postgres"
  instance_class      = "db.t3.micro"
  publicly_accessible = true
  password            = var.db_password
}

resource "aws_instance" "app" {
  count         = length(var.subnets)
  ami           = "ami-0exemplo"
  instance_type = "t3.micro"
  subnet_id     = var.subnets[count.index]

  tags = {
    Projeto = "loja"
  }
}

module "vpc" {
  source = "terraform-aws-modules/vpc/aws"
}
"#),
        ArquivoEntrada::novo("variables.tf", r#"variable "db_password" {
  type = string
}

variable "subnets" {
}

variable "ambiente" {
  type    = string
  default = "prod"
}
"#),
        ArquivoEntrada::novo("outputs.tf", r#"output "senha_banco" {
  value = var.db_password
}

output "bucket" {
  value = aws_s3_bucket.assets.id
}
"#),
    ]
}
