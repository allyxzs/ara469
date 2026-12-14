output "senha_banco" {
  value = var.db_password
}

output "bucket" {
  value = aws_s3_bucket.assets.id
}
