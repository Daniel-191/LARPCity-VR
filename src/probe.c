#include <openxr/openxr.h>
#include <stdio.h>
#include <string.h>

static int check(XrInstance instance, XrResult result, const char *operation) {
    if (XR_SUCCEEDED(result)) return 1;
    char label[XR_MAX_RESULT_STRING_SIZE] = "see OpenXR result code";
    if (instance) xrResultToString(instance, result, label);
    fprintf(stderr, "%s failed (%d, %s)\n", operation, (int)result, label);
    return 0;
}

int main(void) {
    XrInstance instance = XR_NULL_HANDLE;
    XrInstanceCreateInfo info = {XR_TYPE_INSTANCE_CREATE_INFO};
    strcpy(info.applicationInfo.applicationName, "LarpCity Rift S probe");
    info.applicationInfo.apiVersion = XR_MAKE_VERSION(1, 0, 0);
    if (!check(instance, xrCreateInstance(&info, &instance), "OpenXR runtime connection"))
        return 1;

    int status = 1;
    XrInstanceProperties runtime = {XR_TYPE_INSTANCE_PROPERTIES};
    XrSystemGetInfo request = {XR_TYPE_SYSTEM_GET_INFO};
    request.formFactor = XR_FORM_FACTOR_HEAD_MOUNTED_DISPLAY;
    XrSystemId system = XR_NULL_SYSTEM_ID;
    XrSystemProperties headset = {XR_TYPE_SYSTEM_PROPERTIES};
    uint32_t count = 0;
    XrViewConfigurationView eyes[2] = {
        {XR_TYPE_VIEW_CONFIGURATION_VIEW}, {XR_TYPE_VIEW_CONFIGURATION_VIEW}
    };

    if (!check(instance, xrGetInstanceProperties(instance, &runtime), "Runtime details")) goto done;
    printf("Runtime: %s\n", runtime.runtimeName);
    if (!check(instance, xrGetSystem(instance, &request, &system), "Headset detection")) goto done;
    if (!check(instance, xrGetSystemProperties(instance, system, &headset), "Headset details")) goto done;
    printf("Headset reported by runtime: %s\n", headset.systemName);
    printf("Tracking capabilities: orientation=%u position=%u\n",
           headset.trackingProperties.orientationTracking, headset.trackingProperties.positionTracking);
    if (!check(instance, xrEnumerateViewConfigurationViews(instance, system,
               XR_VIEW_CONFIGURATION_TYPE_PRIMARY_STEREO, 2, &count, eyes), "Primary stereo views")) goto done;
    if (count != 2) {
        fprintf(stderr, "Expected two views, received %u\n", count);
        goto done;
    }
    for (uint32_t i = 0; i < count; ++i)
        printf("%s recommended eye texture: %u x %u\n", i == 0 ? "Left" : "Right",
               eyes[i].recommendedImageRectWidth, eyes[i].recommendedImageRectHeight);
    puts("PASS: runtime, headset and stereo configuration detected.");
    status = 0;
done:
    if (!check(instance, xrDestroyInstance(instance), "Runtime cleanup")) status = 1;
    return status;
}
