let schema = import "review-product-schema.ncl" in
schema.make_review_product_template {
  state_dir = "target/review-product-template-demo/state",
  template_id = "remora-default-review-product-template",
}
