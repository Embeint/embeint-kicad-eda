// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! `include/3d_enums.h`: the 3D viewer's declared enumerations. Each is an `enum class`, so
//! its underlying type is `int` and every `int` is one of its values.

use crate::scoped_enum;

scoped_enum! {
    /// `ROTATION_DIR`: rotation direction for the 3d canvas.
    RotationDir {
        X_CW = 0,
        X_CCW = 1,
        Y_CW = 2,
        Y_CCW = 3,
        Z_CW = 4,
        Z_CCW = 5,
    }
}

scoped_enum! {
    /// `CAMERA_TYPE`: camera types.
    CameraType {
        TRACKBALL = 0,
    }
}

scoped_enum! {
    /// `PROJECTION_TYPE`: camera projection types (saved in the config file and used in the
    /// UI).
    ProjectionType {
        ORTHO = 0,
        PERSPECTIVE = 1,
    }
}

scoped_enum! {
    /// `GRID3D_TYPE`: grid types.
    Grid3dType {
        NONE = 0,
        GRID_1MM = 1,
        GRID_2P5MM = 2,
        GRID_5MM = 3,
        GRID_10MM = 4,
    }
}

scoped_enum! {
    /// `RENDER_ENGINE`: render engine mode.
    RenderEngine {
        OPENGL = 0,
        RAYTRACING = 1,
    }
}

scoped_enum! {
    /// `MATERIAL_MODE`: render 3d model shape materials mode.
    MaterialMode {
        /// Use all material properties from model file.
        NORMAL = 0,
        /// Use only diffuse material properties.
        DIFFUSE_ONLY = 1,
        /// Use a gray shading based on diffuse material.
        CAD_MODE = 2,
    }
}

scoped_enum! {
    /// `VIEW3D_TYPE`: specific directions, movement commands and specific levels.
    View3dType {
        VIEW3D_TOP = 0,
        VIEW3D_BOTTOM = 1,
        VIEW3D_LEFT = 2,
        VIEW3D_RIGHT = 3,
        VIEW3D_FRONT = 4,
        VIEW3D_BACK = 5,
        VIEW3D_FLIP = 6,
        VIEW3D_PAN_UP = 7,
        VIEW3D_PAN_DOWN = 8,
        VIEW3D_PAN_LEFT = 9,
        VIEW3D_PAN_RIGHT = 10,
        VIEW3D_ZOOM_IN = 11,
        VIEW3D_ZOOM_OUT = 12,
        VIEW3D_PIVOT_CENTER = 13,
        VIEW3D_FIT_SCREEN = 14,
    }
}
