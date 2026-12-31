// ytm-rs-plus: projectM's calls that could throw, for Rust (src/ui/milkdrop.rs), which no C++
// exception may reach: each returns false instead. Not part of projectM; update.py keeps it.

#include <projectM-4/projectM.h>

extern "C" bool ytm_projectm_render(projectm_handle instance, uint32_t fbo)
{
    try
    {
        projectm_opengl_render_frame_fbo(instance, fbo);
        return true;
    }
    catch (...)
    {
        return false;
    }
}

extern "C" bool ytm_projectm_resize(projectm_handle instance, size_t width, size_t height)
{
    try
    {
        projectm_set_window_size(instance, width, height);
        return true;
    }
    catch (...)
    {
        return false;
    }
}

extern "C" bool ytm_projectm_load(projectm_handle instance, const char* data, bool smooth)
{
    try
    {
        projectm_load_preset_data(instance, data, smooth);
        return true;
    }
    catch (...)
    {
        return false;
    }
}
