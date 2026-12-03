# UpdateQuestionConfigBody

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**name** | Option<**String**> |  | [optional]
**question** | Option<**String**> |  | [optional]
**help_text** | Option<**String**> |  | [optional]
**r#type** | Option<**String**> | One of nps, slider, star, thumbs, choice, multi, emoji, scale. | [optional]
**num_stars** | Option<**f64**> |  | [optional]
**min** | Option<**f64**> |  | [optional]
**max** | Option<**f64**> |  | [optional]
**default_value** | Option<**f64**> |  | [optional]
**label_negative** | Option<**String**> |  | [optional]
**label_positive** | Option<**String**> |  | [optional]
**custom_options** | Option<[**Vec<models::CreateQuestionConfigBodyCustomOptionsInner>**](CreateQuestionConfigBodyCustomOptionsInner.md)> |  | [optional]
**sub_question_ids** | Option<**Vec<String>**> |  | [optional]
**always_show_sub_questions** | Option<**bool**> |  | [optional]
**sub_question_conditions** | Option<[**Vec<models::SubQuestionCondition>**](SubQuestionCondition.md)> |  | [optional]
**comment_box_condition** | Option<[**models::QuestionCondition**](QuestionCondition.md)> |  | [optional]
**comment_box_prompt** | Option<**String**> |  | [optional]
**reporting_order** | Option<**f64**> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


