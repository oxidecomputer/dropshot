pub trait MyTrait: 'static {
    type Situation: dropshot::ServerContext;
    fn handler_xyz(
        rqctx: RequestContext<Self::Situation>,
    ) -> impl ::core::future::Future<
        Output = Result<HttpResponseOk<()>, HttpError>,
    > + Send + 'static;
}
/// Support module for the Dropshot API trait [`MyTrait`](MyTrait).
#[automatically_derived]
pub mod my_trait_mod {
    use super::*;
    /// Generate a _stub_ API description for [`MyTrait`], meant for OpenAPI
    /// generation.
    ///
    /// Unlike [`api_description`], this function does not require an implementation
    /// of [`MyTrait`] to be available, instead generating handlers that panic.
    /// The return value is of type [`ApiDescription`]`<`[`StubContext`]`>`.
    ///
    /// The main use of this function is in cases where [`MyTrait`] is defined
    /// in a separate crate from its implementation. The OpenAPI spec can then be
    /// generated directly from the stub API description.
    ///
    /// ## Example
    ///
    /// A function that prints the OpenAPI spec to standard output:
    ///
    /// ```rust,ignore
    /// fn print_openapi_spec() {
    ///     let stub = my_trait_mod::stub_api_description().unwrap();
    ///
    ///     // Generate OpenAPI spec from `stub`.
    ///     let spec = stub.openapi("MyTrait", "0.1.0");
    ///     spec.write(&mut std::io::stdout()).unwrap();
    /// }
    /// ```
    ///
    /// [`MyTrait`]: MyTrait
    /// [`api_description`]: my_trait_mod::api_description
    /// [`ApiDescription`]: dropshot::ApiDescription
    /// [`StubContext`]: dropshot::StubContext
    #[automatically_derived]
    pub fn stub_api_description() -> ::std::result::Result<
        dropshot::ApiDescription<dropshot::StubContext>,
        dropshot::ApiDescriptionBuildErrors,
    > {
        let mut dropshot_api = dropshot::ApiDescription::new()
            .tag_config({
                let mut tags = ::std::collections::HashMap::new();
                tags.insert(
                    "apple".to_string(),
                    dropshot::TagDetails {
                        description: Some("a".into()),
                        external_docs: None,
                    },
                );
                tags.insert(
                    "banana".to_string(),
                    dropshot::TagDetails {
                        description: Some("b".into()),
                        external_docs: None,
                    },
                );
                tags.insert(
                    "cherry".to_string(),
                    dropshot::TagDetails {
                        description: Some("c".into()),
                        external_docs: None,
                    },
                );
                tags.insert(
                    "mango".to_string(),
                    dropshot::TagDetails {
                        description: Some("m".into()),
                        external_docs: None,
                    },
                );
                tags.insert(
                    "quince".to_string(),
                    dropshot::TagDetails {
                        description: Some("q".into()),
                        external_docs: None,
                    },
                );
                tags.insert(
                    "zebra".to_string(),
                    dropshot::TagDetails {
                        description: Some("z".into()),
                        external_docs: None,
                    },
                );
                dropshot::TagConfig {
                    allow_other_tags: true,
                    policy: dropshot::EndpointTagPolicy::Any,
                    tags,
                }
            });
        let mut dropshot_errors: Vec<dropshot::ApiDescriptionRegisterError> = Vec::new();
        {
            let endpoint_handler_xyz = dropshot::ApiEndpoint::new_for_types::<
                (),
                Result<HttpResponseOk<()>, HttpError>,
            >(
                "handler_xyz".to_string(),
                dropshot::Method::GET,
                "application/json",
                "/xyz",
                dropshot::ApiEndpointVersions::All,
            );
            if let Err(error) = dropshot_api.register(endpoint_handler_xyz) {
                dropshot_errors.push(error);
            }
        }
        if !dropshot_errors.is_empty() {
            Err(dropshot::ApiDescriptionBuildErrors::new(dropshot_errors))
        } else {
            Ok(dropshot_api)
        }
    }
    /// Given an implementation of [`MyTrait`], generate an API description.
    ///
    /// This function accepts a single type argument `ServerImpl`, turning it into a
    /// Dropshot [`ApiDescription`]`<ServerImpl::`[`Situation`]`>`.
    /// The returned `ApiDescription` can then be turned into a Dropshot server that
    /// accepts a concrete `Situation`.
    ///
    /// ## Example
    ///
    /// ```rust,ignore
    /// /// A type used to define the concrete implementation for `MyTrait`.
    /// ///
    /// /// This type is never constructed -- it is just a place to define your
    /// /// implementation of `MyTrait`.
    /// enum MyTraitImpl {}
    ///
    /// impl MyTrait for MyTraitImpl {
    ///     type Situation = /* context type */;
    ///
    ///     // ... trait methods
    /// }
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     // Generate the description for `MyTraitImpl`.
    ///     let description = my_trait_mod::api_description::<MyTraitImpl>().unwrap();
    ///
    ///     // Create a value of the concrete context type.
    ///     let context = /* some value of type `MyTraitImpl::Situation` */;
    ///
    ///     // Create a Dropshot server from the description.
    ///     let log = /* ... */;
    ///     let server = dropshot::ServerBuilder::new(description, context, log)
    ///         .start()
    ///         .unwrap();
    ///
    ///     // Run the server.
    ///     server.await
    /// }
    /// ```
    ///
    /// [`ApiDescription`]: dropshot::ApiDescription
    /// [`MyTrait`]: MyTrait
    /// [`Situation`]: MyTrait::Situation
    #[automatically_derived]
    pub fn api_description<ServerImpl: MyTrait>() -> ::std::result::Result<
        dropshot::ApiDescription<<ServerImpl as MyTrait>::Situation>,
        dropshot::ApiDescriptionBuildErrors,
    > {
        let mut dropshot_api = dropshot::ApiDescription::new()
            .tag_config({
                let mut tags = ::std::collections::HashMap::new();
                tags.insert(
                    "apple".to_string(),
                    dropshot::TagDetails {
                        description: Some("a".into()),
                        external_docs: None,
                    },
                );
                tags.insert(
                    "banana".to_string(),
                    dropshot::TagDetails {
                        description: Some("b".into()),
                        external_docs: None,
                    },
                );
                tags.insert(
                    "cherry".to_string(),
                    dropshot::TagDetails {
                        description: Some("c".into()),
                        external_docs: None,
                    },
                );
                tags.insert(
                    "mango".to_string(),
                    dropshot::TagDetails {
                        description: Some("m".into()),
                        external_docs: None,
                    },
                );
                tags.insert(
                    "quince".to_string(),
                    dropshot::TagDetails {
                        description: Some("q".into()),
                        external_docs: None,
                    },
                );
                tags.insert(
                    "zebra".to_string(),
                    dropshot::TagDetails {
                        description: Some("z".into()),
                        external_docs: None,
                    },
                );
                dropshot::TagConfig {
                    allow_other_tags: true,
                    policy: dropshot::EndpointTagPolicy::Any,
                    tags,
                }
            });
        let mut dropshot_errors: Vec<dropshot::ApiDescriptionRegisterError> = Vec::new();
        {
            let endpoint_handler_xyz = dropshot::ApiEndpoint::new(
                "handler_xyz".to_string(),
                <ServerImpl as MyTrait>::handler_xyz,
                dropshot::Method::GET,
                "application/json",
                "/xyz",
                dropshot::ApiEndpointVersions::All,
            );
            if let Err(error) = dropshot_api.register(endpoint_handler_xyz) {
                dropshot_errors.push(error);
            }
        }
        if !dropshot_errors.is_empty() {
            Err(dropshot::ApiDescriptionBuildErrors::new(dropshot_errors))
        } else {
            Ok(dropshot_api)
        }
    }
}
